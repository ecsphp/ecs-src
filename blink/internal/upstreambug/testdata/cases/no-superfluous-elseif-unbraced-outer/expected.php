<?php

function f($q, $a, $b)
{
    if ($q) if ($a) { return; }
    if ($b) { foo(); }

    while ($q) if ($a) { return; }
    if ($b) { foo(); }
}
