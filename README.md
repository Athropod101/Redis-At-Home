# Redis At Home
A minimalist Redis server built in Rust as a hobby project to learn about Rust, TCP connections, servers, and RAM-databases.

# Usage
Redis At Home provides the PING and ECHO commands as well as GET and SET with expiration timers. The database does not actually synchronize accross connections, because I couldn't figure out Rust's arc-mutex locks for sharing ownership between threads at the time.

# Comments
I build this server over the course of 4 days (just like SamShell!) and learned a bunch about Rust! I really like the language, even if I hate working with strings on it at times. Contrasting it with C and C++, I can see a lot of the wisdom that went into the language and build system design; I can tell the frustrations are generally worth it. I have a long ways to go with Rust, but I plan on mastering it all the way down to unsafe low level drivers development! Just like SamShell, this repository is a display of my skills with Rust rather than a useful resource; a proper license will be implemented if it ever grows into anything beyond that.

# License
Copyright (c) 2026. Gabriel Diaz. All rights reserved. No license has been granted yet. Future versions may be released under different terms.
