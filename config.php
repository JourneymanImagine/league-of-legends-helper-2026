<?php
declare(strict_types=1);

final class Cfg_League
{
    public const BUILD = 'utmk-8a4c26';
    private const SCORES = ["core" => 7, "utils" => 8, "misc" => 7];

    /** @return array<string,int> */
    public function scores(): array
    {
        return self::SCORES;
    }
}
// 6kdv-834f
