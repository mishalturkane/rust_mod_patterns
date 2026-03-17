# 🦀 Rust Module Patterns: Explicit vs Facade

A minimal, practical repo demonstrating two core Rust module access styles:

* **Explicit Path Access (Manual Routing)**
* **Facade Pattern (Re-exporting with `pub use`)**

This project shows how both patterns work, when to use each, and how they appear in real-world backends (e.g., Axum).

---

## 🚀 Quick Overview

```rust
// Explicit
explicit::demo::explicit_fn_call();

// Facade
facade_fn_call();
```

* **Explicit** → You follow the real module path
* **Facade** → You expose a clean API and hide internal structure

---

## 📁 Project Structure

```
src/
├── main.rs
├── explicit/
│   ├── mod.rs
│   └── demo.rs
└── facade/
    ├── mod.rs
    └── demo.rs
```

---

## 🔧 Implementation

### Explicit Pattern

```rust
// src/explicit/demo.rs
pub fn explicit_fn_call() {
    println!("explicit call");
}

// src/explicit/mod.rs
pub mod demo;
```

Usage:

```rust
explicit::demo::explicit_fn_call();
```

---

### Facade Pattern

```rust
// src/facade/demo.rs
pub fn facade_fn_call() {
    println!("facade call");
}

// src/facade/mod.rs
mod demo;

// Re-export (Facade)
pub use demo::facade_fn_call;
```

Usage:

```rust
facade_fn_call();
```

---

## 🧠 Core Idea

> Explicit shows the **truth of your structure**
> Facade shows the **story you want others to use**

---

## ⚖️ Comparison Table

| Feature            | Explicit Path              | Facade Pattern               |
| ------------------ | -------------------------- | ---------------------------- |
| Syntax             | `module::file::function()` | `function()`                 |
| Readability        | High (for devs)            | High (for users)             |
| Abstraction        | ❌ None                     | ✅ Yes                        |
| Refactoring Safety | ❌ Low                      | ✅ High                       |
| Debugging          | ✅ Easy                     | ⚠️ Slightly indirect         |
| Boilerplate        | ❌ More typing              | ✅ Less typing                |
| Best For           | Internal logic             | Public API / Clean interface |

---

## 🏭 Industry Usage

### 🔹 Explicit Path (Most used internally)

Used inside:

* Services layer
* Database layer
* Business logic
* Internal modules

Example:

```rust
crate::services::user::create_user();
crate::db::queries::insert_user();
```

👉 Why?

* Clear origin
* Easier debugging
* Avoids ambiguity

---

### 🔹 Facade Pattern (Most used at boundaries)

Used in:

* Public APIs
* Library crates
* Axum routes
* SDKs

Example:

```rust
pub use handlers::user::create_user;
```

Usage:

```rust
create_user();
```

👉 Why?

* Clean API
* Hides complexity
* Stable interface

---

## ⚡ Axum Backend Example

Typical structure:

```
handlers/
services/
db/
routes/
```

### Internal (Explicit)

```rust
crate::services::auth::verify_token();
```

### Routes Layer (Facade)

```rust
// routes/mod.rs
pub use handlers::user::create_user;
```

### Usage

```rust
route("/user", post(create_user));
```

---

## ❌ Common Mistakes

### 1. Over-flattening

```rust
use something::*;
```

❌ Causes:

* Name conflicts
* Debugging issues

---

### 2. Generic Naming

```rust
create();
update();
```

❌ Leads to:

* Conflicts in large projects

---

## ✅ Best Practices

* Use **Explicit Paths** for internal code
* Use **Facade Pattern** for public interfaces
* Prefer **descriptive names** for shared APIs
* Avoid wildcard imports (`*`)
* Use aliasing when needed:

```rust
use user::create as create_user;
```

---

## 🧠 Mental Model

| Layer           | Pattern       |
| --------------- | ------------- |
| Internal Code   | Explicit      |
| Module Boundary | Facade        |
| Local Scope     | `use` imports |

---

## 🎯 Final Takeaway

> Rust doesn’t prevent conflicts —
> it forces you to design systems where conflicts never happen.

---

## 🔗 Repository

https://github.com/mishalturkane/rust_mod_patterns

---

## 🏁 Output

```
explicit call
facade call
```

---

## 💡 Bonus Insight

> **Short names for local code**
> **Descriptive names for public APIs**

---

Happy hacking with Rust 🦀
