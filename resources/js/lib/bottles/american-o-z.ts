import {
    amber,
    black,
    brown,
    cream,
    dark,
    gold,
    green,
    look,
    navy,
    pale,
    red,
    silver,
    tan,
    white,
    wine,
    wood,
    type Looks,
} from './look';

/** American whiskeys, Orphan Barrel to Yellowstone. */
export const americanOToZ: Looks = {
    'Orphan Barrel': [
        look('square', 'cork', black, 'panel', '#2f4a35', '#e0b968'),
        { 'Orphan Barrel Night Sage 25 Year': { paper: '#3b2f55', ink: '#d9cfe6', whiskey: dark } },
    ],
    'Pappy Van Winkle': [
        look('tall', 'foil', '#8a1f1f', 'arch', '#d9bd86', brown),
        {
            'Pappy Van Winkle 20 Year': { topColor: '#c9a14a' },
            'Pappy Van Winkle 23 Year': { topColor: '#7d1f24', ink: '#5a1a1a', whiskey: dark },
        },
    ],
    "Parker's Heritage": [look('squat', 'cork', black, 'strip', navy, '#d9b566', dark)],
    Peerless: [look('faceted', 'cork', silver, 'slanted', cream, wine), { 'Peerless Rye': { ink: green } }],
    Penelope: [
        look('column', 'cork', wood, 'band', white, gold, pale),
        {
            'Penelope Barrel Strength': { paper: '#24272e', whiskey: amber },
            'Penelope Architect': { paper: '#e8e2d6', ink: navy },
            'Penelope Toasted Barrel': { paper: '#8a3f2a', ink: cream, whiskey: amber },
            'Penelope Rye': { paper: '#3d6a52', ink: cream },
            'Penelope Wheated': { paper: '#e7cf8d', ink: brown },
            'Penelope American Light Whiskey': { paper: '#9fc3d6', ink: navy, whiskey: '#e3b75a' },
        },
    ],
    Pikesville: [look('square', 'cork', '#26352a', 'panel', '#d6d3a5', '#24402b')],
    'Rabbit Hole': [
        look('tapered', 'cork', black, 'slanted', '#24508f', white, pale),
        {
            'Rabbit Hole Cavehill': { paper: '#b0372c' },
            'Rabbit Hole Boxergrail': { paper: '#2f7a55' },
            'Rabbit Hole Dareringer': { paper: '#7a2346', whiskey: amber },
        },
    ],
    'Rare Hare': [look('decanter', 'ball', gold, 'printed', white, '#f1d9a0', dark)],
    Rebel: [
        look('tall', 'cap', black, 'panel', '#a92427', white),
        { 'Rebel 10 Year Single Barrel': { shape: 'dumpy', top: 'cork', paper: black, ink: gold, whiskey: dark } },
    ],
    Redemption: [
        look('apothecary', 'cork', black, 'panel', '#8a3a24', cream, pale),
        {
            'Redemption Rye': { paper: '#26262a', ink: cream },
            'Redemption High Rye Bourbon': { paper: '#a5562a' },
            'Redemption Wheated Bourbon': { paper: '#c49a45', ink: black },
        },
    ],
    'Redwood Empire': [
        look('squat', 'cork', wood, 'arch', '#d8c9a3', '#5a2a1c'),
        {
            'Redwood Empire Emerald Giant': { paper: '#2f6a4a', ink: cream },
            'Redwood Empire Lost Monarch': { paper: '#b5552f', ink: cream },
            'Redwood Empire Grizzly Beast': { paper: '#3d2a20', ink: tan },
        },
    ],
    Remus: [
        look('square', 'cork', black, 'full', '#23201e', '#d5b36a'),
        { 'George Remus Straight Bourbon': { paper: '#e9dcbc', ink: black } },
    ],
    Rittenhouse: [look('tall', 'cap', black, 'panel', '#7a1f1f', '#e8c98a')],
    'Rock Hill Farms': [look('decanter', 'ball', '#cfd6da', 'printed', white, '#f0dcb0')],
    'Rossville Union': [look('flask', 'cork', black, 'panel', '#2b2522', tan)],
    "Rowan's Creek": [look('long', 'dip', '#7a2a1c', 'full', '#e6cfa0', '#6b2a1a')],
    "Russell's Reserve": [
        look('dumpy', 'cork', '#4b3a30', 'band', '#ece0c2', red),
        {
            "Russell's Reserve 6 Year Rye": { ink: '#2f6a45' },
            "Russell's Reserve 13 Year": { paper: white, ink: '#24508f', whiskey: dark },
            "Russell's Reserve 15 Year": { paper: '#2b2b2f', ink: '#d9b566', whiskey: dark },
            "Russell's Reserve Single Barrel": { topColor: brown, paper: '#7a2f20', ink: cream },
            "Russell's Reserve Single Barrel Rye": { topColor: wood, paper: '#2f6a6d', ink: cream },
        },
    ],
    'Sagamore Spirit': [
        look('square', 'cork', '#7a2420', 'panel', white, black),
        {
            'Sagamore Spirit Cask Strength Rye': { topColor: black, paper: '#26262a', ink: white, whiskey: dark },
            'Sagamore Spirit Double Oak Rye': { topColor: '#a5642c', paper: '#c98f4f' },
        },
    ],
    Sazerac: [
        look('tall', 'cap', '#efe3c3', 'printed', white, '#fbe9bd'),
        {
            'Sazerac 18 Year Rye': {
                shape: 'long',
                top: 'foil',
                topColor: '#1f4a33',
                label: 'full',
                paper: '#1d211e',
                ink: silver,
                whiskey: dark,
            },
            'Thomas H. Handy Sazerac': {
                shape: 'long',
                top: 'foil',
                topColor: '#d9572f',
                label: 'full',
                paper: '#7a2420',
                ink: '#f0d9b0',
            },
            'Mister Sam Tribute': {
                shape: 'square',
                top: 'cork',
                topColor: '#8f9296',
                label: 'band',
                paper: '#4b1f20',
                ink: silver,
                whiskey: dark,
            },
        },
    ],
    "Seagram's": [
        look('tall', 'cap', '#b62a2c', 'panel', white, red, pale),
        {
            "Seagram's VO": { topColor: gold, paper: '#efe2c4', ink: black },
            "Seagram's VO Gold": { topColor: gold, paper: '#d9b04c', ink: black },
        },
    ],
    "Shenk's": [look('long', 'cork', '#d99a34', 'band', '#efe0bb', '#8a4a1c')],
    'Smoke Wagon': [
        look('slim', 'cap', black, 'full', '#24211f', '#e6d3a8'),
        {
            'Smoke Wagon Small Batch': { paper: '#7a2420' },
            'Smoke Wagon Uncut Unfiltered': { paper: '#1f3a5a', whiskey: dark },
        },
    ],
    'Smooth Ambler': [
        look('column', 'cork', black, 'band', '#e6d2a3', brown),
        {
            'Old Scout Straight Bourbon': { paper: '#c69a5c' },
            'Smooth Ambler Contradiction': { paper: '#33485a', ink: cream },
        },
    ],
    Stagg: [
        look('dumpy', 'cork', '#8f9296', 'band', '#26211f', white, dark),
        {
            'George T. Stagg': {
                shape: 'long',
                top: 'foil',
                topColor: '#26262a',
                label: 'full',
                paper: '#1b1a1a',
                ink: silver,
            },
        },
    ],
    Starlight: [look('square', 'cork', wood, 'panel', '#2c3a4f', cream)],
    Stellum: [
        look('column', 'cork', '#26262a', 'band', '#e4ddcf', '#33363d'),
        { 'Stellum Single Barrel Rye': { paper: '#33463d', ink: '#e4ddcf' } },
    ],
    'Still Austin': [
        look('cylinder', 'cork', wood, 'full', '#d9663a', cream),
        {
            'Still Austin The Artist': { paper: '#3a7f86' },
            'Still Austin Cask Strength Bourbon': { paper: '#8a2a3a', whiskey: dark },
        },
    ],
    "Stranahan's": [
        look('column', 'cap', '#b9bcc0', 'slanted', '#e3b43c', black),
        {
            "Stranahan's Blue Peak": { paper: '#2f6f9f', ink: white },
            "Stranahan's Sherry Cask": { topColor: '#7a2a35', paper: '#7a2a35', ink: cream, whiskey: '#8d2f1b' },
        },
    ],
    'Swear Jar': [look('apothecary', 'cork', black, 'panel', '#d6b25e', black)],
    TX: [
        look('squat', 'cork', '#7a5a3c', 'printed', white, '#fbe6bd'),
        { 'TX Blended Whiskey': { topColor: '#b99a72', whiskey: pale } },
    ],
    Templeton: [
        look('cylinder', 'cork', black, 'panel', '#e6d6af', black),
        {
            'Templeton Rye 6 Year': { paper: '#2b3a44', ink: cream },
            'Templeton Rye 10 Year': { paper: '#26221f', ink: gold, whiskey: dark },
        },
    ],
    'Ten High': [look('tall', 'cap', black, 'panel', '#1c1c1e', white)],
    'Thomas S. Moore': [look('column', 'cork', black, 'full', '#241d1f', '#d19a5a', '#9a321b')],
    Tincup: [look('faceted', 'cap', '#c3c6c9', 'panel', '#e8dfc9', '#7a2a1c'), { 'Tincup Rye': { ink: '#2f6a45' } }],
    'Town Branch': [look('squat', 'cork', black, 'printed', white, cream)],
    Traveller: [look('slim', 'cork', '#e6dcc6', 'band', white, '#7a2a1c')],
    'Uncle Nearest': [
        look('square', 'cork', black, 'arch', '#1d1b1a', '#d9b566'),
        {
            'Uncle Nearest 1884': { paper: '#e6d9b8', ink: black },
            'Uncle Nearest Straight Rye': { paper: '#24452f' },
        },
    ],
    'Van Winkle': [
        look('tall', 'foil', '#8a2a22', 'band', '#e0c78f', '#6b1f1a'),
        {
            'Van Winkle Special Reserve 12 Year': {
                topColor: '#23384f',
                label: 'full',
                paper: '#e9d6a4',
                ink: '#23384f',
            },
        },
    ],
    'Very Old Barton': [
        look('tall', 'cap', '#e6dcc6', 'band', '#26221f', '#e6cf97'),
        { 'Very Old Barton 86 Proof': { paper: '#efe2c4', ink: black } },
    ],
    'Virgin Bourbon': [look('tall', 'cap', '#a5642c', 'panel', '#efe0bb', '#8a2a1c')],
    'W.L. Weller': [
        look('tall', 'cap', gold, 'arch', green, '#ecd9a3'),
        {
            'Weller Special Reserve': { topColor: '#24573a' },
            'Weller Antique 107': { topColor: '#9c2024', paper: '#8f2024' },
            'Weller 12 Year': { topColor: black, paper: '#191a1c' },
            'W.L. Weller Full Proof': { paper: '#23427f' },
            'W.L. Weller Single Barrel': { paper: '#d4662c', ink: '#fbe9c4' },
            'W.L. Weller C.Y.P.B.': { paper: '#f6f1e4', ink: '#a5812f' },
            'William Larue Weller': {
                shape: 'long',
                top: 'foil',
                topColor: '#7a2030',
                label: 'full',
                paper: '#241f20',
                ink: silver,
                whiskey: dark,
            },
        },
    ],
    Westward: [
        look('tapered', 'cork', wood, 'panel', '#33302e', '#e0a968'),
        {
            'Westward Stout Cask': { paper: '#17171a', whiskey: dark },
            'Westward Pinot Noir Cask': { paper: '#5f1f3a', ink: '#f0d6c0', whiskey: '#8d2f1b' },
        },
    ],
    WhistlePig: [
        look('tapered', 'cork', wood, 'arch', '#efe4c6', '#2f4a2f'),
        {
            'WhistlePig 12 Year Old World': { topColor: '#26262a', paper: '#6d1f3a', ink: '#ecd9b0' },
            'WhistlePig 15 Year': { topColor: navy, paper: '#24427a', ink: '#f0e6cc' },
            'WhistlePig 18 Year Double Malt': { topColor: gold, paper: '#b8923f', ink: black, whiskey: dark },
            'WhistlePig 6 Year PiggyBack Rye': { topColor: '#4a4a4a', label: 'slanted', paper: '#2f5a3a', ink: cream },
            'WhistlePig PiggyBack Bourbon': { topColor: '#4a4a4a', label: 'slanted', paper: '#6e2a22', ink: cream },
            'WhistlePig FarmStock Rye': { topColor: '#24508f', paper: '#e8ddc0', ink: '#24508f' },
            'WhistlePig HomeStock': { topColor: '#a5442f', paper: '#e8ddc0', ink: '#a5442f' },
            'WhistlePig The Boss Hog': {
                top: 'ball',
                topColor: '#b9bcc0',
                paper: '#1d1d20',
                ink: silver,
                whiskey: dark,
            },
        },
    ],
    'Widow Jane': [look('column', 'cork', black, 'full', '#e9dcbd', black)],
    'Wild Turkey': [
        look('tapered', 'cork', '#7a2f20', 'band', '#f0e6cf', '#7a2f20'),
        {
            'Wild Turkey 101 8 Year': { topColor: gold },
            'Wild Turkey 101 Rye': { topColor: '#2f5a3a', ink: '#2f5a3a' },
            'Wild Turkey 81': { topColor: black, ink: black, whiskey: pale },
            'Wild Turkey Rare Breed': {
                shape: 'dumpy',
                topColor: wood,
                label: 'strip',
                paper: '#e6d2a3',
                ink: '#5a2a1c',
            },
            'Wild Turkey Rare Breed Rye': {
                shape: 'dumpy',
                topColor: '#2f5a3a',
                label: 'strip',
                paper: '#2f5a3a',
                ink: cream,
            },
            'Wild Turkey Kentucky Spirit': { shape: 'squat', topColor: brown, label: 'printed', ink: '#fbe6bd' },
            'Wild Turkey Longbranch': {
                shape: 'column',
                topColor: wood,
                label: 'printed',
                ink: '#fbe9c8',
                whiskey: '#c4782b',
            },
            "Wild Turkey Master's Keep": {
                shape: 'decanter',
                topColor: '#b98d4c',
                label: 'printed',
                ink: '#f3d9a0',
                whiskey: dark,
            },
        },
    ],
    'Wilderness Trail': [
        look('square', 'cork', wood, 'panel', '#efe4c8', '#8a2a1c'),
        {
            'Wilderness Trail Rye': { paper: '#24563b', ink: cream },
            'Wilderness Trail High Rye Bottled in Bond': { paper: '#23385a', ink: cream },
        },
    ],
    Willett: [
        look('column', 'foil', '#1c1b1b', 'band', '#efe6d0', black),
        {
            'Willett Family Estate Bourbon': { topColor: '#4b2a5a' },
            'Willett Family Estate Rye': { topColor: '#24563b' },
            'Willett Pot Still Reserve': { shape: 'pot-still', label: 'strip', paper: '#e6cf97', whiskey: '#b9701f' },
        },
    ],
    'Woodford Reserve': [
        look('flask', 'foil', '#1c1b1b', 'strip', '#e9dcbd', black),
        {
            'Woodford Reserve Rye': { topColor: '#2b3f55', paper: '#2b3f55', ink: cream },
            'Woodford Reserve Double Oaked': { topColor: '#6b6257', paper: '#5a3a28', ink: cream, whiskey: '#7d2b10' },
            'Woodford Reserve Double Double Oaked': {
                topColor: '#5a2a1c',
                paper: '#26201d',
                ink: '#d9a968',
                whiskey: '#54200d',
            },
            'Woodford Reserve Malt': { topColor: '#a5642c', paper: '#b87a3f', ink: cream },
            'Woodford Reserve Wheat Whiskey': { topColor: '#c49a45', paper: '#d9b866' },
            'Woodford Reserve Batch Proof': {
                topColor: '#7a2a22',
                paper: '#1f1c1b',
                ink: '#e9dcbd',
                whiskey: '#7d2b10',
            },
            "Woodford Reserve Master's Collection": {
                shape: 'pot-still',
                top: 'cork',
                topColor: '#4a2c1a',
                whiskey: dark,
            },
        },
    ],
    Woodinville: [
        look('square', 'cork', wood, 'panel', '#b98d4c', '#2b1a10'),
        { 'Woodinville Straight Rye': { paper: '#7f8f62' } },
    ],
    'Wyoming Whiskey': [look('cylinder', 'cork', white, 'panel', white, '#a5342a')],
    Yellowstone: [
        look('long', 'cork', '#c9a14a', 'band', '#e9d6a4', brown),
        {
            'Yellowstone Limited Edition': {
                shape: 'flask',
                topColor: black,
                label: 'panel',
                paper: '#26262a',
                ink: '#d9b566',
                whiskey: dark,
            },
            'Yellowstone American Single Malt': { paper: '#7a8f9a', ink: white, whiskey: pale },
        },
    ],
};
