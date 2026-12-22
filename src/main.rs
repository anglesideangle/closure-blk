use libublk::helpers::IoBuf;
use libublk::io::{UblkDev, UblkQueue};
use libublk::{BufDesc, UblkError, UblkFlags, UblkRuntime, ctrl::UblkCtrlBuilder};
use std::sync::Arc;

// The whole IO logic: a null device completes every request in full
async fn handle_io_cmd(q: &UblkQueue, tag: u16) -> i32 {
    (q.get_iod(tag).nr_sectors << 9) as i32
}

// One task per tag: it serves every request that uses this tag
async fn io_task(q: &UblkQueue, tag: u16) -> Result<(), UblkError> {
    // IO buffer for exchanging data with /dev/ublkbN
    let buf = IoBuf::<u8>::new(q.dev().dev_info().max_io_buf_bytes as usize);

    // FETCH: tell the driver this tag is ready for a request
    q.submit_io_prep_cmd(tag, BufDesc::Slice(buf.as_slice()))
        .await?;

    loop {
        let res = handle_io_cmd(q, tag).await;

        // COMMIT_AND_FETCH: complete this request, wait for the next one
        q.submit_io_commit_cmd(tag, BufDesc::Slice(buf.as_slice()), res)
            .await?;
    }
}

// Runs on its own thread, once per queue
fn q_fn(qid: u16, dev: &Arc<UblkDev>) {
    // Tokio current-thread runtime parked inside io_uring_enter: CQEs
    // wake the io tasks, and this returns once every task is done
    UblkRuntime::run_io_tasks(dev, qid, |q, tag| async move { io_task(&q, tag).await }).unwrap();
}

fn main() {
    // Create the ublk device
    let ctrl = Arc::new(
        UblkCtrlBuilder::default()
            .name("async_null")
            .nr_queues(2)
            .dev_flags(UblkFlags::UBLK_DEV_F_ADD_DEV)
            .build()
            .unwrap(),
    );

    // Stop the device on Ctrl+C. The handler is never freed, so it keeps
    // only a weak reference: `ctrl` still drops at the end of main, and
    // that drop deletes the device.
    let weak = Arc::downgrade(&ctrl);
    ctrlc::set_handler(move || {
        if let Some(ctrl) = weak.upgrade() {
            let _ = ctrl.kill_dev();
        }
    })
    .unwrap();

    // Serve the device until it is stopped
    ctrl.run_target(
        // target initialization: a 250 GiB device
        |dev| {
            dev.set_default_params(250_u64 << 30);
            Ok(())
        },
        // queue IO logic
        |qid, dev| q_fn(qid, dev),
        // runs once the device is started
        |ctrl| ctrl.dump(),
    )
    .unwrap();
}
