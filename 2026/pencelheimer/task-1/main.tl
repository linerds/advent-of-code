local type Comparator = function<T>(T, T): boolean
local function least(a: number, b: number): boolean return a < b end
local function most(a: number, b: number): boolean return a > b end

local function get_keys_sorted_by_value<K, V>(tbl: {K:V}, sort_function: Comparator<V>): {K}
  local keys = {}
  for key in pairs(tbl) do table.insert(keys, key) end

  table.sort(keys, function(a: K, b: K): boolean return sort_function(tbl[a], tbl[b]) end)

  return keys
end

local function main()
  local input = arg[1] or error("Provide input file name")
  local mode = arg[2] or error("Provide mode: most|least")

  local all: {string:integer} = {}

  for line in io.lines(input) do
    all[line] = (all[line] or 0) + 1
  end

  local sorted = get_keys_sorted_by_value(all, mode == "least" and least or most)

  local a: number = tonumber(sorted[1])
  local b: number = tonumber(sorted[2])
  local c: number = tonumber(sorted[3])

  print(a*b*c)
end

main()
