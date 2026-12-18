<?php

class ThisGenericType
{
    /**
     * @param Builder<$this> $qurey
     */
    public function scopeListed(Builder $query): void
    {
    }
}
-----
<?php

class ThisGenericType
{
    /**
     * @param Builder<$this> $query
     */
    public function scopeListed(Builder $query): void
    {
    }
}
