# Evidence and Reproduction Index

This index keeps exact experiment coordinates out of the README without removing them from the public record.

## Status boundary

- Run class: `DEVELOPMENT_ONLY`
- Current deployment result: no CapabilityCertificate
- A0 admission: not authorized
- Confirmation: not performed
- Production authority: none
- Evidence baseline merge: `c30448fce9dc3eff3c666b1cde4af7559f18b288`
- Exact-main CI: [run 46883181870](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/actions/runs/46883181870), completed `success` for that merge commit

The document-only publication change that contains this index does not alter any retained experiment identity or result.

## Core C0-D evidence

The dataset SHA-256 shared by the four formal C0-D comparisons is:

```text
196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798
```

| Slice | Source ref | Config SHA-256 | Canonical sealed-plan SHA-256 | Arms | Assertions | Result |
| --- | --- | --- | --- | ---: | ---: | --- |
| Native / Adaptive | `58c0f23fd84982c6beff2665e1e44716ab67378d` | `6c10faa7a2b1fd8a3d52d430835715085f7c64c703b78e87a476e5ba8e742e32` | `cbcc1bc85896fb9ca39c8670fe7c6ecdc3593be5df140254583e346c83236b7d` | 8 | 10 | both Worlds `CONSISTENT_NEGATIVE_SIGNAL` |
| Native / Shadow / Adaptive | `c51e2698f3948bd7271fe48dd84f4edffd0f211c` | `8df9410d0436d79a7ae0d681af00b2790c63fd151c4cddf5e69ceacb47cd9dcc` | `cd703a827794933634260e6f84047e67b977c0780632e3dd3e41564747480866` | 12 | 12 | both Worlds `SIDECAR_OVERHEAD_CONSISTENT` |
| Native / ObserverOnly / Shadow | `c09e04f7c69afaad27ce70b1211e20d1583fd3c5` | `f537d6121c93aa79d68f5817cd312e1094f314b93ee7e71800112507f4c81a27` | `1dd2e0599ba975cc7046faff7de7e2143d1ff6bd8d79ef90fb204895c6da88ea` | 12 | 13 | formal Worlds `COMBINED_OVERHEAD_CONSISTENT`, with a retained pre-seal observer counterexample |
| Native / ObserverOnly / LearnOnly / Shadow | `b1ab5e0b27d7189c92d5828ba1a7d4467c899db6` | `3b14f2d71ef5334243320250ff5ff4df9aff794f10531cbbc143a9bdc49662ff` | `70b3bafbf92d4878878d501b343761d37bc2a724c954c1abd1b09690c464f8fd` | 16 | 14 | Stable `MIXED_OR_NULL`; phase shift `GRID_OVERHEAD_CONSISTENT` |

“Canonical sealed-plan SHA-256” is the plan identity recorded by the independently reconciled bundle. It is distinct from the byte hash of the sealed-plan file.

### Native / Adaptive

- Contract: [`c0d-native-adaptive-development-contract.md`](c0d-native-adaptive-development-contract.md)
- Sealed plan source: [`c0d-native-adaptive-development-plan-v2.sealed.json`](../veritrail/c0d-native-adaptive-development-plan-v2.sealed.json)
- Sealed-plan file SHA-256: `107e8accf676127b3c552d9ab9eba86f941d8819a8f1722b7f083a0777bb7176`
- Formal artifact root: [`attempt-004`](../artifacts/development/c0d-native-adaptive/attempt-004/)
- Rust report: [`development-report.json`](../artifacts/development/c0d-native-adaptive/attempt-004/development-report.json)
- Independent result reconciliation: [`independent-reconciliation.json`](../artifacts/development/c0d-native-adaptive/attempt-004/independent-reconciliation.json)
- Independent bundle reconciliation: [`independent-bundle-reconciliation.json`](../artifacts/development/c0d-native-adaptive/attempt-004/independent-bundle-reconciliation.json)
- VeriTrail report: [`report.md`](../artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-002/report.md)
- Rejected first VeriTrail run: [`veritrail-run-001-rejected`](../artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-001-rejected/)

### Sidecar decomposition

- Contract: [`c0d-sidecar-decomposition-development-contract.md`](c0d-sidecar-decomposition-development-contract.md)
- Sealed plan source: [`c0d-sidecar-decomposition-development-plan-v1.sealed.json`](../veritrail/c0d-sidecar-decomposition-development-plan-v1.sealed.json)
- Sealed-plan file SHA-256: `2765eb4598b32f7878e13eace98df8fdf74a9230063497e81fa2f2372a8ac846`
- Formal artifact root: [`attempt-001`](../artifacts/development/c0d-sidecar-decomposition/attempt-001/)
- Rust report: [`sidecar-decomposition-report.json`](../artifacts/development/c0d-sidecar-decomposition/attempt-001/sidecar-decomposition-report.json)
- Independent result reconciliation: [`independent-reconciliation.json`](../artifacts/development/c0d-sidecar-decomposition/attempt-001/independent-reconciliation.json)
- Independent bundle reconciliation: [`independent-bundle-reconciliation.json`](../artifacts/development/c0d-sidecar-decomposition/attempt-001/independent-bundle-reconciliation.json)
- VeriTrail report: [`report.md`](../artifacts/development/c0d-sidecar-decomposition/attempt-001/veritrail-run-001/report.md)

### Observer decomposition

- Contract: [`c0d-observer-decomposition-development-contract.md`](c0d-observer-decomposition-development-contract.md)
- Sealed plan source: [`c0d-observer-decomposition-development-plan-v1.sealed.json`](../veritrail/c0d-observer-decomposition-development-plan-v1.sealed.json)
- Sealed-plan file SHA-256: `4181c219aa97e0ea6e357919ccb9671bf43460b99b12a35a7041ed1836eba90e`
- Formal artifact root: [`attempt-001`](../artifacts/development/c0d-observer-decomposition/attempt-001/)
- Retained pre-seal artifact root: [`preseal-001`](../artifacts/development/c0d-observer-decomposition/preseal-001/)
- Rust report: [`observer-decomposition-report.json`](../artifacts/development/c0d-observer-decomposition/attempt-001/observer-decomposition-report.json)
- Independent result reconciliation: [`independent-reconciliation.json`](../artifacts/development/c0d-observer-decomposition/attempt-001/independent-reconciliation.json)
- Independent bundle reconciliation: [`independent-bundle-reconciliation.json`](../artifacts/development/c0d-observer-decomposition/attempt-001/independent-bundle-reconciliation.json)
- VeriTrail report: [`report.md`](../artifacts/development/c0d-observer-decomposition/attempt-001/veritrail-run-001/report.md)

### Policy-stage decomposition

- Contract: [`c0d-policy-stage-decomposition-development-contract.md`](c0d-policy-stage-decomposition-development-contract.md)
- Contract file SHA-256: `5e10f45f48b3556ea498f4fba1382599ec8db3a8f16b2aa1109ed9d822a1b880`
- Sealed plan source: [`c0d-policy-stage-decomposition-development-plan-v2.sealed.json`](../veritrail/c0d-policy-stage-decomposition-development-plan-v2.sealed.json)
- Sealed-plan file SHA-256: `643c140211b4a84439a3d4324e083807877e7e274d7749ab9b3dd11f5f15b2d2`
- Rejected plan: [`c0d-policy-stage-decomposition-development-plan-v1.rejected.json`](../veritrail/c0d-policy-stage-decomposition-development-plan-v1.rejected.json)
- Formal artifact root: [`attempt-001`](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/)
- Rust report: [`policy-stage-decomposition-report.json`](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/policy-stage-decomposition-report.json)
- Independent result reconciliation: [`independent-reconciliation.json`](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/independent-reconciliation.json)
- Independent bundle reconciliation: [`independent-bundle-reconciliation.json`](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/independent-bundle-reconciliation.json)
- VeriTrail report: [`report.md`](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-run-001/report.md)

## Earlier qualified slices

These coordinates support the mechanism narrative in the research report. They remain Development observations, not Capability evidence.

| Slice | Qualified source / config boundary | Primary retained evidence |
| --- | --- | --- |
| M0 E0 | source `27f1b2d33dbb0ddca8b1f17b10b72da5d19ba8cb`; config `63f0b901ad835515fff5e2472e05fd311ba94a29a1a4107dfb17590fdcb2ea10` | [`artifacts/development/e0`](../artifacts/development/e0/) |
| M0 Feedback | source `5cf066ea57acb5e8fffa125d6070b1e0f7e9a9ac`; config `c4a04673820871a769a992a5e88705503517f5403b7046b2043067caad0df7ed` | [`artifacts/development/feedback-e0`](../artifacts/development/feedback-e0/) and [`artifacts/development/e2`](../artifacts/development/e2/) |
| M0 Composition | source `bee4050a6d0db90577dc2dd480baee7472c2168a`; config `50cff096f7837861f236bea607c95bbae0d81bfe2d7a73beb15184f0de6a0166` | [`artifacts/development/composition-e0`](../artifacts/development/composition-e0/) and [`artifacts/development/e3`](../artifacts/development/e3/) |
| World matrix | source `cbff01a0c5d866c468de114e03c4c5af1ce011cf`; per-World configs are bound in sealed plans | [`artifacts/development/world-matrix/attempt-001`](../artifacts/development/world-matrix/attempt-001/) |
| M1 Predictor | source `1a7ce1b7d0f9b693b5eef4bbfbfdec6ed14336e8`; config `ac444d04e9ac58272970c8904ca5ea792105569fb26ce1d5fa982bc9b688c231` | [`artifacts/development/m1`](../artifacts/development/m1/) and [`artifacts/development/m1-e0`](../artifacts/development/m1-e0/) |
| M1 counterexamples | source `3b93c4dafa607ea96452cc24ae45c04863a4bdd6`; exact S1/S2 configs in v2 plans | [`artifacts/development/m1-worlds/attempt-001`](../artifacts/development/m1-worlds/attempt-001/) |
| M3 Feedback retention | source `9de4462ed850de4c86568ce2aa11b6a451c148df`; config `b48230a7652ef99ef93d7a03386dd2b66a8f48583003795c3074379583833a52` | [`artifacts/development/m3-worlds`](../artifacts/development/m3-worlds/) and [`artifacts/development/m3-e0`](../artifacts/development/m3-e0/) |
| M3 burst counterexample | source `4eca0dc13fd6e53379ed16bb764e723b4265db2c`; config `635185aaad228fd3790520dfd0d37c414c5fd98ff5e34ec8d6bb461555e38723` | [`artifacts/development/m3-worlds/attempt-002/b1`](../artifacts/development/m3-worlds/attempt-002/b1/) |
| C0 foundation | source `a28ca80946664074da0bb425a7e6bada4afedc60`; config `6ff4819bc2dbde75c5fe25f6f20d23264e32621cb6db3c7f7bd05d7f08115d0c`; dataset `2755fac96ea89add7ac9a364e0710d50f841c986f6da743441092a4df0a06480` | [`artifacts/development/c0-foundation`](../artifacts/development/c0-foundation/) |
| C0-D WSL preflight | source `787a70601528cb16e5909fec360cbae4a5886511`; config `2e38748bb1afb80cfbb1e0538c610364807939440fff7de8885ff716f88aad08` | [`artifacts/development/c0d-wsl-preflight`](../artifacts/development/c0d-wsl-preflight/) |

## Reproduction entry points

The repository CI is the maintained full gate:

```powershell
cargo fmt --check
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
```

Linux C0-D execution is intentionally bound to the contract and sealed-plan coordinates above. Do not regenerate a result into an existing formal artifact directory and do not reinterpret a rejected or pre-seal run as formal evidence.

The exact commands and environment requirements for each C0-D slice are in its contract. The reports under each `veritrail-run-*` directory state the assertions that were evaluated. Independent reconciliation files are the authority for agreement between production results and separately implemented calculations.

## Failure and contradiction archive

First failures are retained under [`artifacts/history`](../artifacts/history/). They include compile and lint failures, environment-coordinate failures, cgroup boundary failures, plan-sealing failures, identity mismatches, reconciliation defects, contamination, shell quoting failures, and delivery failures.

These files are not strategy evidence. They preserve the first observed contradiction and the reason a later candidate or plan version exists.

## Interpretation rule

Use the narrowest retained statement:

- a completed run is not automatically qualified;
- a qualified harness is not a positive strategy result;
- a positive local marginal is not net workload value;
- Development is not Confirmation;
- a result in one definition domain does not authorize another domain;
- no CapabilityCertificate means no applicability or runtime-authority work is required for deployment.
