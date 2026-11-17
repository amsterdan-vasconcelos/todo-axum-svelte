CREATE INDEX lists_name_id_idx ON lists(name, id);
CREATE INDEX tasks_list_name_id_idx ON tasks(list_id, name, id);

DROP INDEX tasks_list_id_idx;
