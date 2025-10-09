-- Kill any existing connections to this database
DO
$$
DECLARE
    r RECORD;
BEGIN
    FOR r IN (SELECT pid FROM pg_stat_activity WHERE datname = 'kaftan_store' AND pid <> pg_backend_pid())
    LOOP
        EXECUTE 'SELECT pg_terminate_backend(' || r.pid || ');';
    END LOOP;
END
$$;

-- Drop and recreate the schema
DROP SCHEMA public CASCADE;
CREATE SCHEMA public;

-- Optional: re-grant privileges (useful if you're not superuser)
GRANT ALL ON SCHEMA public TO aggie;
GRANT ALL ON SCHEMA public TO public;