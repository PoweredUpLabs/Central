# Getting started with Central

A short guide for people using Central.

## Types vs properties: a rule of thumb

Central describes things with **types** (what kind of thing it is) and **properties** (facts about it). Use these rules to pick one.

- **If a kind of thing needs its own fields or behavior, make it a type.** A Book and a Movie have different fields, so they are two types.
- **If it is only a label for sorting and filtering, make it a select property** named for the question it answers: **Role** for a person, **List** for an item, **Category** for a project. Use **multi-select** when something can be more than one: one item can be on both the Grocery list and the Wish list.
- **Give each question its own property,** so no single field gets overloaded.
- **If an answer needs its own details, make it a type and link to it instead.** A role with a description or members is a type, not a select option.
- **Keep Tags for loose, freeform labels only.**
- **Avoid a property named "Kind".** It is easy to mix up with Type.

## Up (parent item) and Across (related item)

On **notes**, Central highlights two properties in the header, right after the type:

- **Up** points to the **parent item** — the note or map one level above yours in a
  hierarchy. Think of a breadcrumb or a chapter outline: this note sits *under* that
  parent. The stored key is `parent` (the same field other types use for dependents);
  the label you see is **Up**.
- **Across** points to **related items** — other notes you want nearby in thought but
  *not* on the same Up line. Use it for “see also” links across your Zettelkasten. The
  stored key is `across`.

**When to use which**

| You mean… | Use | Example |
|---|---|---|
| “This note belongs inside that one” | **Up** (`parent`) | A detail note under a topic map |
| “This note connects to that one, side by side” | **Across** (`across`) | Two essays on the same theme in different branches |
| A task under a project | **Project** (or **Linked projects**), not Up | A task filed under “House renovation” |

Up and Across are **properties**, not types. They do not replace **Links** in the body:
links are whatever you embed in the text; Up and Across are deliberate structure you set
on the note itself. New spaces get both as default user properties on notes; older vaults
pick them up on open ([#198](https://github.com/PoweredUpLabs/Central/issues/198)).

More detail: [`docs/catalog/properties.md`](catalog/properties.md) (rows *up* and *across*).
