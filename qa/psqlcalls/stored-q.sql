set list on; set blob all; set blob all;
select RDB$RELATION_NAME, hex_encode(cast(RDB$VIEW_BLR as varchar(4000) character set octets)) from RDB$RELATIONS where RDB$RELATION_NAME starting 'W' and coalesce(RDB$SYSTEM_FLAG, 0) = 0 order by 1;
select RDB$PROCEDURE_NAME, hex_encode(cast(RDB$PROCEDURE_BLR as varchar(4000) character set octets)) from RDB$PROCEDURES where RDB$PROCEDURE_NAME starting 'A' and coalesce(RDB$SYSTEM_FLAG, 0) = 0 order by 1;
select trim(r.RDB$RELATION_NAME) || '.' || trim(r.RDB$FIELD_NAME) RDB$X_NAME, hex_encode(cast(f.RDB$COMPUTED_BLR as varchar(2000) character set octets)) from RDB$RELATION_FIELDS r join RDB$FIELDS f on f.RDB$FIELD_NAME = r.RDB$FIELD_SOURCE where r.RDB$RELATION_NAME starting 'W' and f.RDB$COMPUTED_BLR is not null order by 1;
select RDB$TRIGGER_NAME, hex_encode(cast(RDB$TRIGGER_BLR as varchar(4000) character set octets)) from RDB$TRIGGERS where RDB$TRIGGER_NAME starting 'T' and coalesce(RDB$SYSTEM_FLAG, 0) = 0 order by 1;
set list off;
