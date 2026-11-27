-- Group roles. Admins can edit/delete any expense, remove members, and change roles.
-- Regular members can edit/delete only expenses they created, and remove only themselves.
CREATE TYPE group_role AS ENUM ('admin', 'member');

ALTER TABLE group_members ADD COLUMN role group_role NOT NULL DEFAULT 'member';

-- Existing groups: the creator becomes admin.
UPDATE group_members m SET role = 'admin'
FROM groups g
WHERE g.id = m.group_id AND g.created_by = m.user_id;
