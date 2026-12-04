; Variable and function definitions: x = 1, f := x -> x^2
[
  (assignment
    left: (symbol) @name)
  (local_assignment
    left: (symbol) @name)
] @item

; Method installations: f ZZ := ..., ZZ + QQ := ..., - ZZ := ..., ZZ ! := ...
[
  (binary_installation
    left: (_) @name)
  (prefix_installation
    left: (_) @name)
  (postfix_installation
    left: (_) @name)
] @item
