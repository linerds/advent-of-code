-- roygbv
local pattern: {string:integer} = { r = 1, o = 2, y = 3, g = 4, b = 5, v = 6 }

local function main()
  local input = arg[1] or error("Provide input data as arg")
  local rearrange = arg[2] and true or false

  if rearrange then
    -- TODO: rearrange
  end

  local sum = 0
  local pre = pattern["r"]
  for c in input:gmatch"." do
    local cur = pattern[c]

    if pre == cur then sum = sum + 6
    elseif pre > cur then sum = sum + (6 - pre + cur)
    else sum = sum + (cur - pre) end

    pre = cur
  end

  print(sum)
end

main()
