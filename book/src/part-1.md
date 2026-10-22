Part I starts from the question the whole book answers: Rust has no function
overloading, so how does it let one name mean different things? Chapter 1 shows
what the language refuses and why, and runs the two programs the book sets out
to explain. Chapters 2 and 3 cover the everyday answers, which you have used
without calling them overloading: traits that accept several argument types,
inference that picks an implementation from the type you expect, and arguments
that can be left out. Chapter 4 shows a stranger answer, used by anyhow and
clap: choosing an implementation by the traits a type implements, on stable
Rust, by exploiting the order in which the compiler looks up methods.
