import {
    black,
    blue,
    brown,
    cream,
    dark,
    gold,
    gray,
    green,
    look,
    navy,
    orange,
    pale,
    red,
    silver,
    tan,
    white,
    wine,
    wood,
    yellow,
    type Looks,
} from './look';

/** American whiskeys, 1792 to Green River. */
export const americanAToG: Looks = {
    '1792': [
        look('squat', 'cork', gold, 'printed', white, cream),
        {
            '1792 Small Batch': { topColor: '#8d7a55' },
            '1792 Bottled in Bond': { label: 'panel', paper: black, ink: gold, whiskey: pale },
            '1792 Sweet Wheat': { topColor: white },
            '1792 Single Barrel': { topColor: wine },
            '1792 Full Proof': { topColor: navy },
        },
    ],
    'Ancient Age': [look('tall', 'cap', gold, 'panel', cream, red)],
    "Angel's Envy": [
        look('tapered', 'cork', wood, 'printed', white, cream),
        {
            "Angel's Envy Rye": { whiskey: pale },
            "Angel's Envy Cask Strength": { topColor: black, whiskey: dark },
            "Angel's Envy Triple Oak": { topColor: brown },
        },
    ],
    "Baker's": [look('cylinder', 'cork', silver, 'strip', black, white)],
    Balcones: [
        look('dumpy', 'cork', wood, 'panel', '#b53a2a', cream),
        {
            'Balcones Baby Blue': { paper: '#3f7ea6' },
            'Balcones Texas 1 Single Malt': { paper: '#d07c2c' },
            'Balcones Lineage': { paper: cream, ink: navy },
        },
    ],
    'Bardstown Bourbon Company': [
        look('column', 'cork', black, 'full', cream, black),
        {
            'Bardstown Bourbon Origin Series Rye': { paper: green, ink: cream },
            'Bardstown Bourbon Origin Series Bourbon': { paper: '#b5652a', ink: cream },
            'Bardstown Bourbon Origin Series High Wheat': { paper: '#d6b25e' },
            'Bardstown Bourbon Origin Series Bottled in Bond': { paper: navy, ink: cream },
        },
    ],
    'Barrell Craft Spirits': [
        look('flask', 'cork', black, 'strip', '#b8763a', white),
        {
            'Barrell Seagrass': { paper: '#6f9a8d' },
            'Barrell Dovetail': { paper: '#7d3143' },
            'Barrell Vantage': { paper: '#4f8aa0' },
            'Barrell Foundation': { paper: cream, ink: black },
        },
    ],
    'Basil Hayden': [
        look('cylinder', 'foil', cream, 'full', cream, black, pale),
        {
            'Basil Hayden Dark Rye': { topColor: '#5a2430', paper: '#5a2430', ink: cream, whiskey: dark },
            'Basil Hayden Toast': { topColor: '#8a4b25', paper: '#d8a878' },
            'Basil Hayden 10 Year': { topColor: black, paper: black, ink: gold },
        },
    ],
    'Belle Meade': [look('tall', 'cork', black, 'panel', cream, green)],
    'Ben Holladay': [look('square', 'cork', black, 'panel', cream, black)],
    Benchmark: [
        look('square', 'cap', black, 'panel', black, white),
        {
            'Benchmark Small Batch': { paper: '#7c2a22' },
            'Benchmark Top Floor': { paper: '#38597a' },
            'Benchmark Bonded': { paper: '#3a5c45' },
            'Benchmark Single Barrel': { paper: '#8a6a34' },
            'Benchmark Full Proof': { paper: gray },
        },
    ],
    Bernheim: [
        look('squat', 'cork', black, 'oval', '#b98d4c', brown),
        { 'Bernheim Barrel Proof': { paper: brown, ink: tan, whiskey: dark } },
    ],
    'Bib & Tucker': [look('apothecary', 'cork', wood, 'printed', white, cream, '#7a3a24')],
    Blackened: [look('column', 'cork', black, 'full', black, '#d9a05a')],
    'Blade and Bow': [look('squat', 'foil', black, 'oval', black, gold)],
    "Blanton's": [
        look('round', 'horse', '#c39a5c', 'torn', cream, brown, '#b05420'),
        {
            "Blanton's Gold": { topColor: '#d9a92f', paper: '#7a2a1c', ink: '#e3c06a' },
            "Blanton's Straight from the Barrel": { topColor: '#7f6a4b', whiskey: '#bd6424' },
        },
    ],
    'Blood Oath': [look('square', 'cork', wood, 'panel', '#3d4a35', tan)],
    'Blue Run': [look('decanter', 'cork', blue, 'printed', white, '#dfe9f5')],
    "Bomberger's": [look('long', 'dip', black, 'band', cream, wine)],
    "Booker's": [look('long', 'dip', black, 'band', cream, brown)],
    'Bowman Brothers': [look('flask', 'cork', wood, 'panel', cream, wine)],
    Breckenridge: [look('dumpy', 'cork', '#5a5148', 'strip', tan, brown)],
    "Brother's Bond": [look('dumpy', 'cork', wood, 'arch', cream, brown)],
    'Buffalo Trace': [look('tall', 'foil', '#6b6257', 'torn', tan, '#7a2d1a')],
    Bulleit: [
        look('flask', 'cap', black, 'strip', '#e08a33', brown, '#c9812b'),
        {
            'Bulleit Rye': { paper: '#a9c25b', ink: '#24421c' },
            'Bulleit Rye 12 Year': { paper: '#4f7a3f', ink: cream },
            'Bulleit 10 Year': { paper: tan, ink: red },
            'Bulleit Bottled in Bond': { paper: '#355b45', ink: cream },
            'Bulleit American Single Malt': { paper: '#35332f', ink: '#e08a33' },
            "Bulleit '87": { paper: '#8f2f25', ink: cream },
        },
    ],
    "Buzzard's Roost": [look('tall', 'cork', black, 'panel', '#2b2b2b', '#d08a3c')],
    'Calumet Farm': [
        look('tall', 'cork', red, 'panel', cream, red),
        { 'Calumet Farm 8 Year': { topColor: navy, ink: navy } },
    ],
    'Cedar Ridge': [
        look('dumpy', 'cork', wood, 'panel', cream, red),
        { 'Cedar Ridge The QuintEssential': { paper: navy, ink: cream } },
    ],
    'Chicken Cock': [
        look('faceted', 'cork', black, 'oval', cream, red),
        { 'Chicken Cock Cotton Club Rye 20 Year': { paper: black, ink: gold } },
    ],
    'Clermont Steep': [look('cylinder', 'cap', '#d3502f', 'arch', white, '#d3502f')],
    "Clyde May's": [
        look('dumpy', 'foil', red, 'full', cream, black),
        { "Clyde May's Alabama Style": { topColor: green, ink: green } },
    ],
    "Cooper's Craft": [
        look('flask', 'cork', wood, 'band', cream, brown),
        { "Cooper's Craft Barrel Reserve": { paper: '#33302c', ink: tan } },
    ],
    'Courage & Conviction': [
        look('long', 'cork', '#8b2430', 'full', cream, '#8b2430', pale),
        { 'Courage & Conviction Bourbon Cask': { topColor: '#c08a2c', ink: '#8a5a14' } },
    ],
    "Dad's Hat": [look('cylinder', 'cork', black, 'panel', cream, black)],
    'David Nicholson': [
        look('tall', 'foil', cream, 'panel', cream, wine),
        { 'David Nicholson Reserve': { topColor: black, paper: black, ink: gold } },
    ],
    'Daviess County': [look('flask', 'foil', black, 'panel', white, navy)],
    'Dry Fly': [look('square', 'cork', wood, 'printed', white, white, '#d29436')],
    'E.H. Taylor': [
        look('long', 'foil', '#e4d9b9', 'full', yellow, '#5a2c14'),
        {
            'E.H. Taylor Single Barrel': { topColor: brown, paper: '#e8d9a8', whiskey: dark },
            'E.H. Taylor Straight Rye': { topColor: cream, paper: '#dfcf9a', ink: '#8a2a1c' },
            'E.H. Taylor Barrel Proof': { topColor: silver, paper: '#dcc65a', ink: '#2f5a35' },
        },
    ],
    'Eagle Rare': [
        look('slim', 'cap', black, 'printed', white, cream),
        {
            'Eagle Rare 17 Year': {
                shape: 'long',
                top: 'foil',
                topColor: navy,
                label: 'full',
                paper: black,
                ink: silver,
            },
            'Double Eagle Very Rare': {
                shape: 'decanter',
                top: 'ball',
                topColor: '#cfd6da',
                ink: silver,
                whiskey: dark,
            },
        },
    ],
    'Early Times': [
        look('square', 'cap', black, 'panel', yellow, black),
        { 'Early Times Bottled in Bond': { topColor: white, paper: white, ink: navy } },
    ],
    'Elijah Craig': [
        look('flask', 'cork', '#3a1f17', 'printed', white, '#f0d4a6'),
        {
            'Elijah Craig Barrel Proof': { topColor: '#6d1f1a', label: 'strip', paper: tan, ink: brown, whiskey: dark },
            'Elijah Craig Rye': { topColor: '#2f5136', label: 'strip', paper: '#5d7a4c', ink: cream },
            'Elijah Craig Toasted Barrel': { label: 'strip', paper: '#e0cfa9', ink: brown },
            'Elijah Craig Toasted Barrel Rye': {
                topColor: '#2f5136',
                label: 'strip',
                paper: '#cfd2a0',
                ink: '#2f5136',
            },
            'Elijah Craig 15 Year Single Barrel': { label: 'panel', paper: '#5b2a20', ink: tan },
            'Elijah Craig 18 Year Single Barrel': { label: 'panel', paper: '#2b3340', ink: tan },
        },
    ],
    'Elmer T. Lee': [look('square', 'foil', black, 'printed', white, '#f1dcae')],
    'Evan Williams': [
        look('square', 'cap', black, 'panel', black, white),
        {
            'Evan Williams Green Label': { topColor: green, paper: green },
            'Evan Williams Bottled-in-Bond': { topColor: white, paper: white, ink: black },
            'Evan Williams 1783': { topColor: '#7a2a1c', paper: cream, ink: brown },
            'Evan Williams Single Barrel': { shape: 'long', top: 'dip', paper: cream, ink: brown },
        },
    ],
    'Ezra Brooks': [
        look('tall', 'cap', black, 'oval', cream, black),
        {
            'Ezra Brooks 99': { paper: black, ink: cream },
            'Ezra Brooks 99 Rye': { topColor: green, paper: green, ink: cream },
            'Old Ezra 7 Year Barrel Strength': { shape: 'square', paper: '#7b2a20', ink: tan, whiskey: dark },
        },
    ],
    FEW: [look('column', 'cork', black, 'full', '#e5d3a5', black), { 'FEW Rye': { paper: '#b9c4b6' } }],
    'Fighting Cock': [look('tall', 'cap', red, 'panel', '#d9412b', yellow)],
    'Four Roses': [
        look('tall', 'cap', '#c9a76a', 'panel', '#f0dcae', wine),
        {
            'Four Roses Small Batch': { shape: 'dumpy', top: 'cork', topColor: wood, label: 'arch', paper: cream },
            'Four Roses Small Batch Select': {
                shape: 'dumpy',
                top: 'cork',
                topColor: '#6b4a34',
                paper: '#6e3b27',
                ink: tan,
            },
            'Four Roses Single Barrel': {
                shape: 'tapered',
                top: 'cork',
                topColor: brown,
                label: 'arch',
                paper: '#4b241b',
                ink: '#e8cfa2',
            },
            'Four Roses Single Barrel Barrel Strength': {
                shape: 'tapered',
                top: 'cork',
                topColor: black,
                label: 'arch',
                paper: tan,
                ink: brown,
            },
            'Four Roses Limited Edition Small Batch': {
                shape: 'dumpy',
                top: 'cork',
                topColor: '#7a3222',
                label: 'printed',
                ink: '#f1d9ae',
            },
        },
    ],
    'Frey Ranch': [
        look('cylinder', 'cork', wood, 'band', yellow, black),
        { 'Frey Ranch Straight Rye': { paper: '#5f8a5a', ink: white } },
    ],
    'Garrison Brothers': [
        look('dumpy', 'dip', black, 'strip', cream, black, dark),
        {
            'Garrison Brothers Cowboy': { topColor: '#7a2a1c', paper: '#7a2a1c', ink: cream },
            'Garrison Brothers Balmorhea': { topColor: '#2f6f86', paper: '#2f6f86', ink: cream },
        },
    ],
    'George Dickel': [
        look('tall', 'cap', cream, 'panel', cream, wine, pale),
        {
            'George Dickel No. 8': { topColor: black, paper: black, ink: tan },
            'George Dickel Rye': { topColor: green, paper: green, ink: cream },
            'George Dickel Bourbon 8 Year': { topColor: orange, paper: '#e2b27a', ink: brown },
            'George Dickel Bottled in Bond': { topColor: brown, paper: '#cdb58a', ink: brown },
            'George Dickel 17 Year Reserve': { topColor: brown, paper: brown, ink: gold, whiskey: dark },
        },
    ],
    'Green River': [
        look('flask', 'cork', black, 'arch', '#1f6a4a', cream),
        {
            'Green River Rye': { paper: '#7c2f2a' },
            'Green River Wheated': { paper: '#c08a35', ink: black },
            'Green River Full Proof': { paper: black, ink: '#6fbf95' },
        },
    ],
};
