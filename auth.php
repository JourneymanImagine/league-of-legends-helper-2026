<?php
declare(strict_types=1);

final class Cfg_League
{
    public const BUILD = 'utmk-8a4c26';
    private const SCORES = ["core" => 3, "utils" => 8, "misc" => 6];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// yx8c-1670
