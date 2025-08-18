
CREATE TABLE payments (
	id serial4 NOT NULL,
	correlation_id uuid NOT NULL,
	value numeric NOT NULL,
	requested_at timestamp NOT NULL,
	processor varchar NULL,
	processed bool DEFAULT false NOT NULL,
	CONSTRAINT payments_pk PRIMARY KEY (id)
);

CREATE INDEX payments_requested_at ON payments (requested_at);
CREATE INDEX payments_correlation_id ON payments (correlation_id);
