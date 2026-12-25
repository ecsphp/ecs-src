<?php

function f($q, $a, $b)
{
    if ($q) if ($a) { return; } elseif ($b) { foo(); }

    while ($q) if ($a) { return; } elseif ($b) { foo(); }
}
