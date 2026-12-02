-- ORDER: roygbv
local RE_ORDER = "rvbgyo"

local POS: {string:integer} = { r = 1, o = 2, y = 3, g = 4, b = 5, v = 6 }
local WHEEL = 6

local function steps(a: integer, b: integer): integer
    return (a - b) % WHEEL
end

local function main()
  local input = arg[1] or error("Provide input data as arg")
  local rearrange = arg[2] ~= nil

  local counts: {string:integer} = { r = 1, o = 0, y = 0, g = 0, b = 0, v = 0 }
  local sum = 0

  local pre = POS["r"]
  for c in input:gmatch"." do
    local cur = POS[c]
    counts[c] = counts[c] + 1

    local d = steps(pre, cur)
    sum = sum + (d == 0 and WHEEL or d)

    pre = cur
  end

  if not rearrange then
    print(sum)
    return
  end

  local re_sum = 0
  pre = POS["r"]
  for c in RE_ORDER:gmatch(".") do
    if counts[c] == 0 then goto continue end

    re_sum = re_sum + (WHEEL * (counts[c] - 1)) + steps(pre, POS[c])

    pre = POS[c]
    ::continue::
  end

  print(re_sum)
end

main()
