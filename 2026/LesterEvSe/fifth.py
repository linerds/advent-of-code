# Preparation Stage
def add(a: str):
    a = int(a)

    def temp(curr: int):
        return a if curr == 0 else curr * 10 + a

    return temp


def mul(a: str):
    a = int(a[1:])

    def temp(curr: int):
        return curr * a

    return temp


def div(a: str):
    a = int(a[1:])

    def temp(curr: int):
        return int(curr / a)

    return temp


def convert(pattern: str):
    new = pattern.split('->')

    # Get rid of newlines. I wonder when I have [1->9]
    # "to" was "9\n" instead of the "9", so I just remove them.
    fr = ''.join(new[0].splitlines())
    to = ''.join(new[1].splitlines())

    def temp(curr: int):
        curr = str(curr)
        res = ""
        
        for ch in curr:
            if ch == fr:
                res += to
            else:
                res += ch

        return int(res)

    return temp


def to_oct(num: int):
    if num < 8:
        return num

    res = ""

    while (num > 0):
        res += str(num & 0b111)
        num >>= 3

    return int(res[::-1])


def bksp(num: int):
    return int(num / 10)


# Calculations
RES = 0

def calc_all(converts, memo, num, ind):
    global RES

    if ind >= 3:
        return

    for fn in converts:
        new_num = fn(num)
        if new_num not in memo:
            memo.add(new_num)
            memo.add((new_num, ind))
            RES += new_num
        elif (new_num, ind) in memo:
            continue

        memo.add((new_num, ind))
        calc_all(converts, memo, new_num, ind+1)


def calc_all_2(converts, memo, num, ind):
    global RES

    for fn in converts:
        new_num = fn(num)
        if new_num >= 10_000 or new_num in memo:
            continue

        memo.add(new_num)
        RES += new_num

        calc_all_2(converts, memo, new_num, ind+1)


def solve(second):
    global RES

    memo = set()
    memo.add(0)

    if not second:
        memo.add((0, 0))
        calc_all(converts, memo, 0, 0)

    else:
        import sys

        # For tricky second part :)
        sys.setrecursionlimit(100_000)
        calc_all_2(converts, memo, 0, 0)

    return RES


if __name__ == "__main__":
    file = open("inputs/input5")
    input = file.read()

    converts = []
    for elem in input.replace('[', '').replace(']', '').split(' '):
        if elem == 'oct':
            converts.append(to_oct)
        elif elem == 'bksp':
            converts.append(bksp)
        elif '->' in elem:
            converts.append(convert(elem))
        elif elem[0] == '/':
            converts.append(div(elem))
        elif elem[0] == '*':
            converts.append(mul(elem))
        else:
            converts.append(add(elem))

    print(solve(True))
