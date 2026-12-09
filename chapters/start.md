# Start here

This companion follows Hillel Wayne’s evolving online guide, not his 2018 print book. Work from the same upstream revision throughout, then try the liveness lab before reading the advanced topics.

![Dispatch phases: idle can receive a request, waiting can enable, ready can serve; every phase can stutter.](../images/dispatch.svg)

## Can a ready job wait forever?

- [TLA+ dispatch model](../examples/Dispatch.tla)
- [Python dispatch explorer](../examples/dispatch.py)
- [Rust dispatch explorer](../examples/dispatch.rs)

The two models have the same three reachable states. Both assume weak fairness of Enable, but only one assumes weak fairness of Serve. In the unfair configuration, Request and Enable can occur once and then Ready can repeat indefinitely, so pending work never clears. This is a progress failure, not a forbidden state or a finite deadlock. The fair configuration still allows Idle to repeat forever when no request arrives.

## Reading map

Use the orientation pages for terminology and workflow, then take the core in order. Topics and examples are stand-alone extensions; the reference is for lookup. Every page links to its boundary in the pinned source. Editorial section numbers are for navigating this reader.
