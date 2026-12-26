# Specify TenantVM membership and per-user authorization

Draft for review · [AttoOS design proposal](https://github.com/atto-os/.github/pull/5)

[Volucro](https://github.com/volucro/tenant-spec) defines the protection domain. This proposal describes how AttoOS binds local domains to a logical TenantVM.

## Membership

Attach requires an authorized manager, a live process incarnation, a supported isolation profile and a budget reservation. Publish the attachment only after installing its restricted domain. Duplicate requests with the same operation ID and payload return the original result. Conflicting reuse fails. A PID or VM name alone conveys no authority.

A process may attach to V and W. V may also attach to Q. Each edge has a distinct generation. Closing one edge stops admission there and leaves independent grants elsewhere intact. At zero attachments a durable VM can remain hibernated. Resume creates fresh edges and rechecks current policy.

## Decisions at the resource boundary

Bind the authenticated principal, tenant, domain, actor delegation and requested object to the operation. Every applicable policy must permit the action. Deny missing context. Carry this binding through queues and asynchronous callbacks. A service acting for a reader cannot use its own write authority to complete the request.

| Request | Expected decision |
| --- | --- |
| Alice reads V's report with a live scoped grant | Allow |
| Bob uses Alice's handle on the same worker | Deny |
| Alice selects W by changing a payload field | Deny |
| Q requests V's report without a local grant | Deny |
| Detached worker retries after PID reuse | Reject stale generation |

## Revocation

Serialize revocation and effect commit at the enforcing resource. A revocation that wins blocks pending commits and dependent grants. A prior committed effect remains recorded. Drain outstanding mappings and device activity before acknowledging full revocation. If enforcement cannot establish this boundary, reject that profile. Audit the decision, generation and operation ID without recording secrets.
