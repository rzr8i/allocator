# Allocator

My minimal, not-so-efficient solution to the contiguous memory allocation problem from [Operating System Concepts](https://www.goodreads.com/book/show/20224521-operating-system-concepts) book.


## Usage
```sh
$ cargo run 1024
allocator> RQ P0 64 F
allocator> RQ P1 100 W
allocator> RQ P2 100 B
allocator> STAT
Addresses [0:63] P0
Addresses [64:163] P1
Addresses [164:263] P2
Addresses [264:1023] Unused
allocator> RL P1
allocator> STAT
Addresses [0:63] P0
Addresses [64:163] Unused
Addresses [164:263] P2
Addresses [264:1023] Unused
allocator> C
allocator> STAT
Addresses [0:63] P0
Addresses [64:163] P2
Addresses [164:1023] Unused
allocator> QUIT
```
