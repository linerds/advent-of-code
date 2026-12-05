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
    fr = new[0]
    to = new[1]

    def temp(curr: int):
        curr = str(curr)
        res = ""
        
        for i in range(len(curr)):
            if curr[i] == fr:
                res += to
            else:
                res += curr[i]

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


LEN = 3
RES = 0

def calc_all(converts, memo, num, ind):
    global RES

    if ind >= LEN:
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

    memo = set()
    memo.add(0)
    memo.add((0, 0))
    
    calc_all(converts, memo, 0, 0)
    print(RES)
