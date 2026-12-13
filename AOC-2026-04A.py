import sys

def combine(a, b):
    result = []
    for x, y in zip(a, b):
        if x == y:
            result.append(x)
        elif x == '?':
            result.append(y)
        elif y == '?':
            result.append(x)
        else:
            return ""
    return result

def solve(barcode):
    for i in range(1, len(barcode)):
        check = barcode[:i]
        for j in range(i, len(barcode), i):
            check = combine(check, barcode[j:j+i])
            if not check:
                break
        if check:
            return i
    return len(barcode)

total = 0
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    total += solve(line)
print(total)
