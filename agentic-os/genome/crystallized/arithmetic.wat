;; Hand-written deterministic counterpart of arithmetic.py, NOT automatic translation.
;; No imports, no WASI, no memory. i32 input products fit in signed i64.
(module
  (func (export "calculate") (param $op i32) (param $a i32) (param $b i32) (result i64)
    local.get $op i32.eqz
    if (result i64)
      local.get $a i64.extend_i32_s local.get $b i64.extend_i32_s i64.add
    else
      local.get $op i32.const 1 i32.eq
      if (result i64)
        local.get $a i64.extend_i32_s local.get $b i64.extend_i32_s i64.mul
      else
        local.get $op i32.const 2 i32.eq
        if (result i64)
          local.get $a i64.extend_i32_s local.get $b i64.extend_i32_s i64.sub
        else unreachable end
      end
    end))
