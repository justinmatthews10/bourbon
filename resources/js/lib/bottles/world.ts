import { amber, black, cream, dark, gold, look, navy, pale, silver, white, wood, type Looks } from './look';

/** Whiskeys from Ireland, Canada, Japan and everywhere else but America and Scotland. */
export const world: Looks = {
    // Ireland
    Bushmills: [
        look('square', 'cap', '#1d1d20', 'panel', '#f0ead8', '#24221f', '#dba544'),
        {
            'Bushmills Black Bush': { paper: '#1d1d1c', ink: '#e6cf97', whiskey: amber },
            'Bushmills 10 Year': { topColor: '#24563b', paper: '#24563b', ink: '#efe0b0' },
            'Bushmills 12 Year': { topColor: '#24427a', paper: '#24427a', ink: '#efe0b0' },
            'Bushmills 21 Year': { topColor: '#6d1a2b', paper: '#33241d', ink: gold, whiskey: dark },
        },
    ],
    Clonakilty: [look('dumpy', 'cork', '#26262a', 'band', '#26262a', white, pale)],
    Connemara: [look('tall', 'foil', '#24563b', 'panel', '#24563b', '#efe0b0', '#3a5a35')],
    Dingle: [look('dumpy', 'cork', '#24457a', 'panel', '#1f4f6d', '#f0dcae', '#e0b04c')],
    Drumshanbo: [look('apothecary', 'cork', '#c9a37a', 'full', '#f2ead8', '#7a3a24', '#e6c36a')],
    Glendalough: [
        look('squat', 'cork', '#26262a', 'printed', white, '#33241a', '#e6b84c'),
        { 'Glendalough Double Barrel': { whiskey: amber, ink: cream } },
    ],
    Jameson: [
        look('tall', 'foil', '#7a1f2c', 'panel', '#f0e6cc', '#24563b', '#2f6a45'),
        {
            'Jameson Black Barrel': { topColor: '#1d1d20', paper: '#1d1d1c', ink: '#e6cf97', whiskey: '#a5541d' },
            'Jameson Caskmates IPA Edition': { topColor: '#5f9a4a', paper: '#e6ecd0', ink: '#24563b' },
            'Jameson 18 Year': {
                shape: 'dumpy',
                top: 'cork',
                topColor: '#1d2a44',
                paper: '#1d2a44',
                ink: gold,
                whiskey: amber,
            },
        },
    ],
    "Keeper's Heart": [look('dumpy', 'cork', wood, 'arch', '#24563b', '#efe0b0')],
    'Knappogue Castle': [
        look('tall', 'foil', '#24427a', 'panel', '#f0ead8', '#24427a', '#e0b04c'),
        { 'Knappogue Castle 16 Year': { topColor: '#6d1a2b', ink: '#6d1a2b', whiskey: amber } },
    ],
    'Method and Madness': [look('column', 'cork', '#26262a', 'printed', white, '#26201c', '#dba544')],
    Midleton: [
        look('square', 'cork', '#6b4a2a', 'panel', '#f0e6cc', '#33241a'),
        {
            'Midleton Barry Crockett Legacy': {
                topColor: '#8a6a34',
                label: 'strip',
                paper: '#c49a45',
                whiskey: '#c4782b',
            },
        },
    ],
    Paddy: [look('tall', 'cap', '#24563b', 'panel', '#f0e6c0', '#24563b', '#dba544')],
    Powers: [
        look('dumpy', 'cap', '#b9302a', 'oval', '#c9342c', white, '#d0912f'),
        {
            "Powers John's Lane": { topColor: '#26262a', paper: '#26262a', ink: gold, whiskey: amber },
            'Powers Three Swallow': { topColor: '#24427a', paper: '#24427a' },
        },
    ],
    'Proper No. Twelve': [look('flask', 'cork', '#1d1d20', 'panel', '#1d1d1c', '#d9b566', '#3a4a2f')],
    Redbreast: [
        look('dumpy', 'foil', '#a5201f', 'band', '#efe2c0', '#7a1f1f', '#4b3a1c'),
        {
            'Redbreast 12 Year Cask Strength': { topColor: '#1d1d20', paper: '#e6cf97' },
            'Redbreast 15 Year': { topColor: '#24563b', ink: '#24563b' },
            'Redbreast 21 Year': { topColor: '#24427a', ink: '#24427a' },
            'Redbreast 27 Year': { topColor: '#7a1f5a', paper: '#d8a9a0', ink: '#6d1a4b' },
            'Redbreast Lustau Edition': { topColor: '#b5562a', ink: '#8a3a1c' },
        },
    ],
    'Roe & Co': [look('cylinder', 'cork', '#4f8a8f', 'band', '#3f7f86', '#f0e6cc', '#d99a34')],
    Slane: [look('square', 'cap', '#1d1d20', 'arch', '#efe4c6', '#7a1f1f', '#1f1c1c')],
    'Spot Whiskeys': [
        look('tall', 'foil', '#24563b', 'panel', '#efe8d2', '#24563b', '#c4832b'),
        {
            'Yellow Spot': { topColor: '#e0b02c', ink: '#b07f14' },
            'Blue Spot': { topColor: '#24508f', ink: '#24508f' },
            'Red Spot': { topColor: '#b02a2a', ink: '#b02a2a', whiskey: dark },
        },
    ],
    Teeling: [
        look('dumpy', 'cork', '#26262a', 'panel', '#efe2c0', black, '#26241f'),
        {
            'Teeling Single Malt': { paper: '#26241f', ink: '#d9b566' },
            'Teeling Single Grain': { paper: '#7a2430', ink: '#f0dcb8' },
        },
    ],
    'The Busker': [look('square', 'cork', '#26262a', 'band', '#c9562c', white, pale)],
    'The Dubliner': [look('square', 'cap', '#1d1d20', 'panel', '#1d2a33', '#e6cf97', '#d99a34')],
    'The Irishman': [look('tall', 'foil', '#33302e', 'panel', '#efe6cc', '#5a3a1c', '#dba544')],
    'The Sexton': [look('faceted', 'cork', '#1d1d20', 'oval', '#cfc6b2', '#1d1d20', '#1f1d1c')],
    'The Tyrconnell': [look('tall', 'foil', '#8a2a3a', 'panel', '#efe4c6', '#8a2a3a', '#dba544')],
    'Tullamore D.E.W.': [
        look('square', 'cap', '#26352f', 'band', '#24452f', '#efe0b0', '#d0912f'),
        {
            'Tullamore D.E.W. 12 Year': { topColor: '#7a1f2c', paper: '#1d1d20', whiskey: amber },
            'Tullamore D.E.W. XO Caribbean Rum Cask': { topColor: '#b5742a', paper: '#c98a3c', ink: black },
        },
    ],
    'West Cork': [look('dumpy', 'cork', '#26262a', 'panel', '#efe8d2', '#b0562a', '#dba544')],
    "Writers' Tears": [
        look('tall', 'foil', '#8a5a34', 'panel', '#efe4c6', '#5a3a1c', '#dba544'),
        { "Writers' Tears Double Oak": { topColor: '#24427a', ink: '#24427a', whiskey: amber } },
    ],

    // Canada
    'Alberta Premium': [
        look('square', 'cap', gold, 'panel', '#efe2c4', '#7a1f1f', '#d99a34'),
        {
            'Alberta Premium Cask Strength Rye': {
                shape: 'faceted',
                top: 'cork',
                topColor: '#e6dcc6',
                label: 'strip',
                paper: '#cfd8de',
                ink: navy,
                whiskey: amber,
            },
        },
    ],
    Bearface: [look('column', 'cap', '#1d1d20', 'printed', white, '#f0e6cc')],
    'Black Velvet': [
        look('square', 'cap', black, 'panel', black, white, '#c9812b'),
        {
            'Black Velvet Reserve': { ink: gold },
            'Black Velvet 12 Year Signature Blend': { topColor: gold, ink: gold },
            'Black Velvet 12 Year Tawny Port Finish': { paper: '#6d1a2b', whiskey: '#9a321b' },
            'Black Velvet 15 Year Select Rye': { paper: '#24452f', ink: '#e6cf97' },
            'Black Velvet 20 Year Heritage Blend': { paper: '#1d2a44', ink: gold, whiskey: amber },
        },
    ],
    'Canadian Club': [
        look('tall', 'cap', '#1d1d20', 'panel', '#f0e6cc', '#33241a', '#d0912f'),
        {
            'Canadian Club Rye': { topColor: '#24563b', paper: '#3f7a4a', ink: white },
            'Canadian Club Reserve 9 Year': { paper: '#1d1d20', ink: gold },
            'Canadian Club Classic 12 Year': { topColor: gold, paper: '#33241a', ink: '#e6cf97' },
            'Canadian Club Chronicles 43 Year': {
                shape: 'square',
                top: 'cork',
                paper: '#24427a',
                ink: '#e6cf97',
                whiskey: dark,
            },
            'Canadian Club Chronicles 44 Year': {
                shape: 'square',
                top: 'cork',
                paper: '#6d1a2b',
                ink: '#e6cf97',
                whiskey: dark,
            },
        },
    ],
    'Canadian Hunter': [look('tall', 'cap', '#a5342a', 'panel', '#e6d2a3', '#7a2a1c', '#d0912f')],
    'Canadian LTD': [look('tall', 'cap', gold, 'panel', '#f0e6cc', '#24427a', '#d99a34')],
    'Canadian Mist': [look('tall', 'cap', '#24508f', 'panel', '#e6eef2', '#24427a', '#d99a34')],
    'Canadian Reserve': [look('tall', 'cap', '#7a1f1f', 'panel', '#f0e6cc', '#7a1f1f', '#d99a34')],
    'Caribou Crossing': [
        look('decanter', 'caribou', '#9a9da2', 'printed', white, '#5a2a12', '#d99a34'),
        { 'Caribou Crossing 18 Year': { topColor: gold, ink: cream, whiskey: amber } },
    ],
    'Crown Royal': [
        look('round', 'ball', gold, 'oval', '#efe0b0', '#4b2a6d', '#c4782b'),
        {
            'Crown Royal Black': { paper: '#1d1d20', ink: gold, whiskey: dark },
            'Crown Royal Northern Harvest Rye': { paper: '#f4efe2', ink: '#8a6a24' },
            'Crown Royal Reserve 12 Year': { paper: '#7a5a2c', ink: '#f6e6bd' },
            'Crown Royal XO': { paper: '#26221f', ink: '#d9b566' },
            'Crown Royal XR': { topColor: '#cfd6da', label: 'printed', ink: '#f0d9a0', whiskey: dark },
            'Crown Royal 18 Year': { paper: '#3a1f55', ink: gold, whiskey: dark },
            'Crown Royal Marquis': { paper: '#33204a', ink: silver, whiskey: '#5a2a1c' },
            'Crown Royal Hand Selected Barrel': { paper: '#8a4a24', ink: cream, whiskey: dark },
            'Crown Royal Single Malt': { paper: '#e6cf97', ink: '#5a3a14' },
            'Crown Royal Noble Collection Barley Edition': { paper: '#c49a45', ink: black },
            'Crown Royal Noble Collection Rye 16 Year': { paper: '#24452f', ink: gold },
            'Crown Royal Noble Collection Winter Wheat': { paper: '#8fb0c4', ink: navy },
        },
    ],
    'Forty Creek': [
        look('dumpy', 'cork', '#26262a', 'panel', '#e9dcbd', '#33241a'),
        {
            'Forty Creek Copper Pot Reserve': { paper: '#a5562a', ink: cream },
            'Forty Creek Confederation Oak': { paper: '#1d1d20', ink: gold, whiskey: dark },
        },
    ],
    "Gibson's Finest": [look('square', 'cap', gold, 'panel', '#f0e6cc', '#24427a', '#d0912f')],
    "J.P. Wiser's": [
        look('square', 'cap', '#1d1d20', 'panel', '#efe4c6', '#7a1f1f', '#d0912f'),
        {
            "J.P. Wiser's Rye": { paper: '#24563b', ink: cream },
            "J.P. Wiser's 10 Year": { paper: '#24427a', ink: cream },
            "J.P. Wiser's 15 Year": { paper: '#6d1a2b', ink: '#f0dcb8', whiskey: amber },
            "J.P. Wiser's 18 Year": { top: 'cork', paper: '#1d1d20', ink: gold, whiskey: amber },
            "J.P. Wiser's 24 Year": { top: 'cork', paper: '#33485a', ink: cream, whiskey: dark },
            "J.P. Wiser's 27 Year": { top: 'cork', paper: '#4b2a5a', ink: cream, whiskey: dark },
            "J.P. Wiser's 42 Year": {
                shape: 'faceted',
                top: 'ball',
                topColor: silver,
                paper: '#1d1d20',
                ink: silver,
                whiskey: dark,
            },
        },
    ],
    'Lohin McKinnon': [look('column', 'cork', '#26262a', 'band', '#efe6d2', '#33485a', pale)],
    'Lord Calvert': [look('tall', 'cap', '#7a1f1f', 'panel', '#e6cf97', '#33241a', '#d99a34')],
    'Lot No. 40': [look('tall', 'cork', '#1d1d20', 'panel', '#d9c08c', '#33241a')],
    Pendleton: [
        look('dumpy', 'cork', '#1d1d20', 'printed', white, '#f6e2b8', '#c4782b'),
        {
            'Pendleton Midnight': { label: 'panel', paper: '#1d2433', ink: '#dfe6ea', whiskey: dark },
            'Pendleton 1910 Rye': { shape: 'column', ink: '#fbe6bd', whiskey: amber },
            "Pendleton Directors' Reserve": { label: 'panel', paper: '#33241a', ink: gold, whiskey: dark },
        },
    ],
    'Pike Creek': [look('tall', 'cork', '#1d1d20', 'panel', '#33485a', '#efe0b0')],
    'Rich & Rare': [
        look('tall', 'cap', gold, 'panel', '#f0e6cc', '#7a1f1f', '#d99a34'),
        { 'Rich & Rare Reserve': { topColor: '#1d1d20', paper: '#1d1d20', ink: gold } },
    ],
    'Royal Winston': [look('decanter', 'ball', gold, 'printed', white, '#5a2a12', '#d99a34')],
    Windsor: [
        look('tall', 'cap', '#24427a', 'panel', '#f0e6cc', '#24427a', '#d99a34'),
        { 'Windsor Reserve': { topColor: '#1d1d20', paper: '#1d1d20', ink: gold } },
    ],

    // Japan
    Hatozaki: [
        look('dumpy', 'cork', '#26262a', 'panel', white, '#24427a', '#e6b84c'),
        { 'Hatozaki Small Batch': { paper: '#24427a', ink: white, whiskey: pale } },
    ],
    Hibiki: [look('faceted', 'ball', '#d9d2c4', 'panel', '#f4ecdc', '#26201c', '#c4782b')],
    Mars: [
        look('tall', 'cap', '#1d1d20', 'panel', '#26262a', white, '#c4782b'),
        { 'Mars Iwai Tradition': { paper: '#6f7f8a', ink: white, whiskey: amber } },
    ],
    Nikka: [
        look('dumpy', 'cap', '#26262a', 'panel', '#d98a78', '#33241a', '#dba544'),
        {
            'Nikka Coffey Malt': { paper: '#26262a', ink: '#e6cf97', whiskey: amber },
            'Nikka Days': { topColor: '#e58a35', paper: '#f6e2b0', ink: '#26262a' },
            'Nikka From the Barrel': {
                shape: 'square',
                topColor: '#cfd2d2',
                label: 'band',
                paper: '#d5d2c8',
                ink: '#26262a',
                whiskey: '#b9601f',
            },
            'Nikka Yoichi 10 Year': { topColor: '#24427a', paper: '#f4efe2', ink: '#24427a' },
        },
    ],
    Suntory: [
        look('square', 'cap', '#26262a', 'band', '#f4efe2', '#26262a', '#e6c36a'),
        {
            'Suntory World Whisky Ao': {
                shape: 'faceted',
                top: 'cork',
                topColor: '#24508f',
                paper: '#24508f',
                ink: white,
                whiskey: '#c4782b',
            },
        },
    ],
    Tenjaku: [look('square', 'cap', '#1d1d20', 'panel', '#f4efe2', '#7a1f1f', '#e0b04c')],
    Yamazaki: [look('tall', 'foil', '#4b3a24', 'panel', '#efe6cc', '#26201c', '#d0912f')],

    // Everywhere else
    Amrut: [
        look('tall', 'foil', '#26262a', 'panel', '#7a2a1c', '#f0d9a0'),
        { 'Amrut Single Malt': { topColor: '#24427a', paper: '#efe6d2', ink: '#24427a' } },
    ],
    Cotswolds: [look('dumpy', 'cork', wood, 'panel', '#f0ead8', '#a5562a', '#c4782b')],
    Indri: [look('dumpy', 'cork', '#26262a', 'panel', '#26262a', '#e0963c')],
    Kavalan: [
        look('column', 'foil', gold, 'band', '#24508f', '#f0dcae'),
        { 'Kavalan Classic Single Malt': { paper: '#7a1f2c' } },
    ],
    'Paul John': [
        look('dumpy', 'foil', '#e0963c', 'panel', '#efe6d2', '#b5562a', pale),
        { 'Paul John Nirvana': { topColor: '#24508f', ink: '#24508f' } },
    ],
    Penderyn: [look('column', 'cork', '#26262a', 'strip', '#1d1d20', '#e0b04c', '#e0b04c')],
    Starward: [look('dumpy', 'cork', wood, 'panel', '#26262a', '#e6cf97', '#a5481a')],
};
