# closure-blk experiment

This is an experiment in content addressed storage for build system artifacts exposed via ublk as erofs images of transitive closures.

## Motivation

terminology:
  "immutable" and "image-based" are overloaded terms.

  - chunk image-based:
    - toplevel references
    - supports >2 generations
    - supports deduplication
    - natively supports delta updates
    - updating and ensuring integrity is complex
  - closure-based:
    - _very_ similar to chunk image-based, same tradeoffs
      - slightly different tradeoffs for intensional vs extensional
    - the unit of software is a build output, rather than a full image
      - a system is defined as the transitive closure of the toplevel build output
    - closure-based systems can be converted into image-based or A/B image-based systems
  - A/B image-based
    - full system images installed to A and B partitions
    - simple, as little state as possible
    - easy integrity and rollbacks
    - W^X
    - needs some kind of chunk storage anyway for fast updates e.g. casync
      - or images could be chunked to enable delta updates against the currently booted image, but that's less efficient
      - you've just added back all the implicit state of chunk image-based systems
      - now you're storing your artifacts 3x and the chunk storage brings back all the implicit state

- closure-based > image-based
  - correctness vs fhs compat
  - build systems naturally produce closures of dependencies
  - arranging those artifacts in a fhs compatible manner is inconvenient and loses information
    - is that information valuable?
      - access control?
      - coexisting software versions
      - dev environments
- closure-based systems currently lack facilities for strong stage 2 boot integrity

- gap for now: linux kernel doesn't support blake3, so sha256 hash must be calculated for entire closure for dm-verity
  - this means verified streaming with dm-verity isn't possible, since the entire thing must be

## Reference

- https://www.youtube.com/watch?v=c_mD9EMCyvM
- https://github.com/dragonflyoss/nydus/blob/main/docs/design/ublk.md
- https://source.android.com/docs/core/ota/virtual_ab
  - notably uses dm-user (out of tree android version of ublk)
- https://snix.dev/docs/components/castore/blobstore-chunking-verified-streaming/
- https://edolstra.github.io/pubs/nspfssd-lisa2004-final.pdf
- https://0pointer.net/blog/fitting-everything-together.html
- https://github.com/composefs/composefs
- https://github.com/dnr/styx
- https://lwn.net/Articles/1010554/
