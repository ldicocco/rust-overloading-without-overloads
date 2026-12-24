Part VII turns the lessons into a library that other people can depend on. The
code of Parts II and IV was written to be read; a published crate is written to be
used, by strangers, for years, on computers we have never seen. Chapter 22 designs
the crate, `tupled`, from the traits up, and defends each choice against the
alternatives of the earlier chapters. Chapter 23 makes the same source compile
for a server and for a microcontroller without a heap, on stable Rust, with real
call syntax for those who have a nightly compiler. Chapter 24 prepares the package
itself: what is in it, what it promises, and how to publish it without regrets.

Every decision about the crate has a number and a reason, where it is made. The
end of Chapter 24 lists them all in one table.
