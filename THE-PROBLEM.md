# The gap between saving work and continuing it

A project owner can spend an afternoon deciding why an import should leave a quantity blank. The final code change might be one line. Six months later, the next maintainer sees the line but has no idea whether it was intentional, whether the change was tested or whether a customer still depends on the old behavior.

The reasoning may be in a chat. The change is in Git. A test result sits in a terminal that closed yesterday. The owner remembers asking someone to check before deploying. Each piece is useful. Finding the right pieces and knowing which still apply is the hard part.

## Three moments when the gap matters

**A session ends mid-task.** The last visible line says a job started. The connection disappears. Repeating the job could duplicate work. Assuming it succeeded could leave work unfinished.

**A different person or model takes over.** The incoming assistant reads an old proposal and starts implementing it. A later decision had replaced the proposal, but only the original participants remembered.

**A project moves.** Two computers have the same source revision. One has the required tools and a pending local operation. The other has neither. The same instructions may lead to different results.

## The question we want to answer

What is the smallest reliable record that lets someone else do the next useful thing?

A good answer preserves the objective, the decisions still in force, the evidence that applies here and the limits of permission. It also admits when part of the record is missing. We can test its usefulness by observing what the next person actually does.

[Try the handoff](HELLO-WORLD.md) · [Read the design principles](PRINCIPLES.md)
