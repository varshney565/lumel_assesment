-- You have a database table deliveries tracking package drop-offs.
-- Schema:
-- • `id` (int, PK)
-- • `driver_id` (int)
-- • `delivery_status` (varchar: 'COMPLETED', 'FAILED', 'LATE')
-- • `attempt_timestamp` (datetime)
-- Write a SQL query to identify "Reliable Drivers".
-- A "Reliable Driver" is defined as a driver who has:
-- 1. Completed at least 5 deliveries in the month of **September 2024**.
-- 2. Maintained a 'COMPLETED' rate of **90% or higher** for that month.
-- Output Columns: driver_id, total_deliveries, success_rate (percentage).
-- Ordering: Order by success_rate descending.


SELECT
    drive_id,
    COUNT(*) As total_deliveries,
    ROUND(
        100.0 * SUM(CASE WHEN delievery_status = 'COMPLETED' THEN 1 ELSE 0 END)
        /COUNT(*),
        2
    )   AS success_rate
From 
    deliveries
WHERE
    attempt_timestamp >= "2024-09-01 00:00:00"
    AND attempt_timestamp < "2024-10-01 00:00:00"
GROUP BY
    driver_id
HAVING
    COUNT(*) >= 5
    AND SUM(CASE WHEN delievery_status = 'COMPLETED' THEN 1 ELSE 0 END) * 100.0
    /COUNT(*) >= 90.0
ORDER BY
    success_rate DESC;