# Tenant membership and security contract

Status: proposal for review; not an implementation or qualification claim.

Specify many-to-many process/TenantVM membership, independently scoped principals and attenuated delegation. All privileged operations must use unforgeable active domain credentials. Define atomic domain switching, revocation linearization, in-flight operations, fault scope and fail-closed behavior. No actor heap is a TenantVM. Require explicit threat model and backend guarantee matrix.

Canonical vision: https://github.com/atto-os/.github/pull/5
