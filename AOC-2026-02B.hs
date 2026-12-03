import Data.List (sortBy)

indexof 'r' = 6
indexof 'o' = 1
indexof 'y' = 2
indexof 'g' = 3
indexof 'b' = 4
indexof 'v' = 5
indexof c = -1

distance i1 i2 = 
  if i2 == i1 then 6 else (i2 - i1) `mod` 6

distanceCalculate i0 [] = 0
distanceCalculate i0 (i1:indexes) = (distance i0 i1) + (distanceCalculate i1 indexes)

distanceTotal indexes = distanceCalculate (indexof 'r') indexes

distanceMax text = distanceTotal sortedIndexes
  where
    indexes = filter (/= -1) $ map indexof text
    sortedIndexes = sortBy (flip compare) indexes

main :: IO ()
main = do
  contents <- getContents
  let solution = distanceMax contents
  print solution
