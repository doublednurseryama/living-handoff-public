# When passing tests leave a question open

“Eighteen checks passed” sounds reassuring. The next question is “On which revision?”

In the fictional Orchard Catalog, revision A passed all 18 checks. Then someone changed the importer. The example for revision B is encouraging. A blank quantity now stays empty. But the team has no result for the latest run.

Throwing away the old evidence would lose something useful. The earlier checks tell a maintainer where to start investigating if a regression appears. Applying that evidence to B would give the maintainer confidence the tests did not earn.

Even a confirmed pass on B would leave other questions open. Was a package built from B? Was that package installed? Did anyone verify the behavior where it matters? Was anyone authorized to publish it?

A good status report can fit in one line. “A passed 18 checks. B shows the intended example. Its test result is unknown.”

[Journal index](README.md) · Next — [Can a project survive its original developer?](07-stewardship.md)
