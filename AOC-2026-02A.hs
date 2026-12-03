indexof 'r' = 0
indexof 'o' = 1
indexof 'y' = 2
indexof 'g' = 3
indexof 'b' = 4
indexof 'v' = 5
indexof c = -1

distance i1 i2 = 
  if i2 == i1 then 6 else (i2 - i1) `mod` 6

distanceTotal i0 [] = 0
distanceTotal i0 (i1:indexes) = (distance i0 i1) + (distanceTotal i1 indexes)

main :: IO ()
main = do
  contents <- getContents
  let indexes = filter (/= -1) $ map indexof contents
  let solution = distanceTotal (indexof 'r') indexes
  print solution
