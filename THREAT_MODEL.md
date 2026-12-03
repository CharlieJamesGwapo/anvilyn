# ANVILYN threat model

The detailed enforced controls and limits are in [docs/SECURITY.md](docs/SECURITY.md); the [roadmap](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md) separates existing protections from future modules. The Windows audit implementation passed the source-bound native acceptance recorded in the 8C report; same-SID/admin and broader-platform limits remain.

| Asset / adversary | Current boundary | Remaining risk / acceptance gate |
| --- | --- | --- |
| Project files versus malicious agent/model output | Central ten-tool read-only ceiling, scoped handles, validated arguments, exclusions and bounded context | A client can act outside ANVILYN; policy is not an OS sandbox |
| Instructions versus malicious project/skill/retrieved content | Content remains data and cannot change the fixed capability ceiling | Heuristic warnings do not eliminate prompt injection; future adapters must preserve trust/source labels |
| Audit records versus other ordinary Windows users | Local8C code atomically supplies protected owner-only DACLs and validates retained handles | Native Windows tests must accept this implementation; legacy insecure stores are rejected |
| Audit records versus same-SID/elevated processes | Persistent descriptor changes are detected before reads/writes; metadata-only schema avoids payload secrets | Same-SID/admin/SYSTEM can alter permissions/history; check+I/O is not atomic; no tamper-evident trust anchor exists |
| Filesystem namespace substitution | No-follow project access, fixed child names, retained Windows handles/no-delete sharing, reparse/hardlink rejection for audit | Owner must control configuration/root/ancestors; hostile concurrent owner processes and unusual filesystems need stronger isolation |
| Compromised tools/dependencies | Locked dependencies, restricted Git invocation, pinned actions, audit/inventory checks | Trusted binary/Git/kernel/toolchain compromise remains outside application policy; audit does not prove no unknown vulnerabilities |
| Network attackers / malicious external MCP servers/plugins | Initial runtime exposes no outbound network, arbitrary process or executable-plugin tools | Proposed network/adapter/secret/workflow modules require explicit new threat models and approvals before implementation |
| Operator mistakes / destructive work | No MCP mutation/deletion/deployment/publication tools; explicit owner CLI flags for scoped skill import | A broad future approval must not be reused for a different operation; binding/expiry/revocation remain future capabilities |
| Compromised CI credentials | Read-only default permissions, pinned actions, no privileged PR-target execution, runtime env allowlists | Review effective repo permissions and protected branches; no signatures/provenance identity are configured |
| Availability / resource exhaustion | Frame/file/context/result/log/lock bounds and bounded startup/shutdown/subprocesses | No general CPU/memory/process sandbox or universal tool-call deadline; runtime serialization/performance needs measurement |

Do not send real credentials, personal projects or production exploits into tests. Use synthetic fixtures, preserve original failures and bind evidence to the actual source snapshot/platform. Unavailable native tests, contacts, legal review or administrative controls remain open gates rather than inferred successes.
