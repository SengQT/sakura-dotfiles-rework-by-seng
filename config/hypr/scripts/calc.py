#!/usr/bin/env python3
"""Super+= : quick calculator in wofi.

Type an expression and press Enter: the answer shows at the top. Enter on the answer
copies it; or type the next expression (use `ans` for the last answer).
Understands + - * / ^ (power) % ( ), x for times, and sqrt, sin, cos, tan, log, ln,
abs, round, pi, e.  e.g.  (12.5+7)*3   2^10   sqrt(2)   3x4
"""
import ast
import re
import math
import operator
import os
import subprocess

NAMES = {
    "pi": math.pi, "e": math.e, "tau": math.tau,
    "sqrt": math.sqrt, "sin": math.sin, "cos": math.cos, "tan": math.tan,
    "asin": math.asin, "acos": math.acos, "atan": math.atan,
    "log": math.log10, "ln": math.log, "log2": math.log2, "exp": math.exp,
    "abs": abs, "round": round, "floor": math.floor, "ceil": math.ceil,
}
OPS = {
    ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul,
    ast.Div: operator.truediv, ast.FloorDiv: operator.floordiv, ast.Mod: operator.mod,
    ast.Pow: operator.pow, ast.USub: operator.neg, ast.UAdd: operator.pos,
}


def evaluate(expr, ans):
    expr = expr.strip().replace("^", "**").replace("×", "*").replace("÷", "/")
    expr = re.sub(r"(?<=\d),(?=\d{3}\b)", "", expr)  # 1,000 -> 1000
    expr = re.sub(r"(?<=[\d)])\s*[xX]\s*(?=[\d(.])", "*", expr)  # 3x4, (2)x(5) -> times
    names = dict(NAMES, ans=ans)

    def ev(n):
        if isinstance(n, ast.Expression):
            return ev(n.body)
        if isinstance(n, ast.Constant) and isinstance(n.value, (int, float)):
            return n.value
        if isinstance(n, ast.BinOp) and type(n.op) in OPS:
            left, right = ev(n.left), ev(n.right)
            if isinstance(n.op, ast.Pow) and abs(right) > 1000:
                raise ValueError("exponent too large")
            return OPS[type(n.op)](left, right)
        if isinstance(n, ast.UnaryOp) and type(n.op) in OPS:
            return OPS[type(n.op)](ev(n.operand))
        if isinstance(n, ast.Name) and n.id in names:
            return names[n.id]
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and callable(names.get(n.func.id)):
            return names[n.func.id](*[ev(a) for a in n.args])
        raise ValueError("not understood")

    return ev(ast.parse(expr, mode="eval"))


def show(value):
    if isinstance(value, float):
        if value.is_integer() and abs(value) < 1e15:
            return str(int(value))
        return f"{value:.10g}"
    return str(value)


def wofi(lines, prompt):
    return subprocess.run(
        ["wofi", "--dmenu", "--prompt", prompt, "--cache-file", "/dev/null", "--lines", str(max(len(lines), 1) + 1)],
        input="\n".join(lines), capture_output=True, text=True,
        cwd=os.path.expanduser("~/.config/wofi"),  # wofi resolves CSS @import from its cwd
    ).stdout.strip()


def main():
    if subprocess.run(["pkill", "-x", "wofi"]).returncode == 0:
        return
    ans, history = 0, []
    expr = wofi([], "Calculate")
    while expr:
        if expr.startswith("= "):  # picked an answer: copy it
            subprocess.run(["wl-copy", "--", expr[2:]])
            subprocess.run(["notify-send", "-a", "Calculator", "-t", "1500", f"{expr[2:]}  copied"])
            return
        try:
            ans = evaluate(expr, ans)
            history.insert(0, f"= {show(ans)}")
            prompt = f"{expr} = {show(ans)}"
        except (ValueError, SyntaxError, ZeroDivisionError, TypeError, OverflowError) as err:
            prompt = f"{expr}: {err}"
        expr = wofi(history[:6], prompt)


if __name__ == "__main__":
    main()
