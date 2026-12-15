# Can a local language model do useful engineering work?

One of the most interesting answers from a local model was a program that failed its own test.

We asked for a small Rust function to flag reasons a project might be blocked. The function recognized a parked project and an interrupted operation. A test expected a third warning for a missing next action. But the example still contained the words “run tests.”

A separate check exercised 240 input combinations and found the expected blockers in every case. The error was in the model's test setup. On a later repair attempt the model fixed the fixture and introduced a new compilation error elsewhere.

That sequence suggests a practical assignment for a local model. Give it a small, explicit task and check the result independently. Also measure how much work the reviewer spends finding and fixing mistakes.

A useful next trial would compare two prompts on the exact same repair. [The experiment notes](../EXPERIMENTS.md) explain why the first exercises could not settle that question.

[Journal index](README.md) · Next — [When passing tests leave a question open](06-tests.md)
