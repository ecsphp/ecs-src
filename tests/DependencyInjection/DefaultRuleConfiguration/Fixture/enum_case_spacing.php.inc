<?php

enum Suit: string
{
    case Hearts = 'h';

    case Spades = 's';
    case Clubs = 'c';

    const FIRST = self::Hearts;
    const LAST = self::Clubs;
}

?>
-----
<?php

enum Suit: string
{
    case Hearts = 'h';

    case Spades = 's';

    case Clubs = 'c';

    const FIRST = self::Hearts;

    const LAST = self::Clubs;
}

?>
