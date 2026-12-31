import {
    amber,
    black,
    cream,
    dark,
    gold,
    greenGlass,
    look,
    navy,
    pale,
    silver,
    white,
    wine,
    wood,
    type Looks,
} from './look';

/** Scotch whiskies. */
export const scotch: Looks = {
    Aberfeldy: [look('squat', 'cork', gold, 'panel', '#2b2a27', gold)],
    Aberlour: [
        look('dumpy', 'foil', wine, 'strip', '#7a1f2c', cream, dark),
        {
            "Aberlour A'bunadh": { top: 'dip', topColor: '#a5201f', label: 'panel', paper: cream, ink: '#7a1f2c' },
            'Aberlour 16 Year': { topColor: navy, paper: navy },
        },
    ],
    Ardbeg: [
        look('tall', 'foil', black, 'arch', '#1b1c1b', '#e6dcb8', greenGlass),
        {
            'Ardbeg Uigeadail': { ink: '#d9b04c' },
            'Ardbeg Corryvreckan': { ink: '#7fc0b0' },
            'Ardbeg Wee Beastie': { topColor: '#a5201f', ink: '#e07a4a' },
        },
    ],
    Arran: [look('cylinder', 'cork', wood, 'printed', white, '#5a3a14', '#dba544')],
    Auchentoshan: [
        look('square', 'cap', black, 'strip', '#26262a', '#e0963c'),
        { 'Auchentoshan American Oak': { paper: '#efe6d2', ink: '#c0562a', whiskey: pale } },
    ],
    Aultmore: [look('dumpy', 'foil', '#33302e', 'panel', '#e6dcc4', black, pale)],
    Balblair: [look('dumpy', 'cork', '#b9bcc0', 'printed', white, '#5a3a14', '#dba544')],
    "Ballantine's": [look('square', 'cap', '#7a4a2a', 'panel', '#efe4c6', '#7a1f1f')],
    Balvenie: [
        look('squat', 'foil', '#33302e', 'panel', '#f2e9d2', '#5a3a1c'),
        {
            'Balvenie 14 Year Caribbean Cask': { topColor: '#a5642c' },
            'Balvenie 16 Year French Oak': { topColor: '#7f5a86' },
            'Balvenie 21 Year PortWood': { topColor: '#6d1a2b', whiskey: dark },
        },
    ],
    Benriach: [
        look('cylinder', 'cork', '#cfd2d2', 'panel', white, '#33485a', pale),
        { 'Benriach The Smoky Ten': { topColor: '#4a4f55', paper: '#d5d8d6', ink: '#26262a' } },
    ],
    Benromach: [look('dumpy', 'cork', '#a5342a', 'panel', '#f2ead8', '#a5342a')],
    Bowmore: [
        look('dumpy', 'foil', '#1d1d20', 'strip', '#efe6d2', black),
        { 'Bowmore 15 Year': { paper: '#1d1d20', ink: '#d9a04c', whiskey: dark } },
    ],
    Bruichladdich: [
        look('dumpy', 'cap', '#b9bcc0', 'printed', white, white, '#54b5ac'),
        { 'Bruichladdich Octomore': { shape: 'long', topColor: '#1d1d20', ink: '#cfd2d2', whiskey: '#26262a' } },
    ],
    "Buchanan's": [
        look('dumpy', 'cap', '#a5201f', 'band', '#efe4c0', '#7a1f1f', '#3f6a35'),
        { "Buchanan's 18 Year Special Reserve": { topColor: gold, paper: '#e6d9b0', ink: '#1f3a2a', whiskey: amber } },
    ],
    Bunnahabhain: [look('dumpy', 'foil', '#1d2430', 'panel', '#1d2430', '#dfe6ea', '#2b211c')],
    'Caol Ila': [look('squat', 'foil', '#33485a', 'panel', '#f0ead8', '#33485a', '#e0b04c')],
    'Chivas Regal': [look('squat', 'cap', '#7a1f2c', 'panel', '#d9c594', '#6d1a2b')],
    'Compass Box': [
        look('tall', 'cork', '#cfc3a5', 'full', '#d8c48a', '#4b3a24', pale),
        { 'Compass Box The Peat Monster': { topColor: '#26352f', paper: '#33514a', ink: '#e6e0c4' } },
    ],
    Craigellachie: [look('cylinder', 'cork', '#4b2a5a', 'full', '#d9c794', '#2b2320', pale)],
    'Cutty Sark': [look('tall', 'cork', black, 'panel', '#1d1d1c', '#e3b43c', '#33261a')],
    Dalwhinnie: [look('squat', 'foil', '#d9c594', 'panel', '#e6d9a8', '#5a4a24', '#e0b04c')],
    Deanston: [look('slim', 'cork', wood, 'band', '#f0ead8', '#a5562a', pale)],
    "Dewar's": [
        look('slim', 'cap', '#b9202a', 'panel', white, '#a5201f', '#dba544'),
        {
            "Dewar's 12 Year": { topColor: '#7a4a2a', paper: '#efe2c4' },
            "Dewar's Double Double 21 Year": {
                shape: 'square',
                top: 'cork',
                topColor: '#33302e',
                paper: '#e6dcc4',
                ink: black,
                whiskey: amber,
            },
        },
    ],
    Edradour: [look('pot-still', 'cork', '#5a1f24', 'strip', '#efe4c6', '#7a1f2c')],
    'Glen Garioch': [look('dumpy', 'cork', '#26262a', 'panel', '#26352f', '#e6dcb8')],
    'Glen Grant': [look('tapered', 'foil', '#8a6a34', 'panel', '#efe6cc', '#4b5a34', '#e6b84c')],
    'Glen Moray': [look('tall', 'foil', '#24457a', 'arch', '#24457a', '#efe0b0', '#e0b04c')],
    'Glen Scotia': [look('dumpy', 'cork', '#1d1d20', 'panel', '#efe6d2', '#7a1f2c')],
    Glenfarclas: [look('dumpy', 'foil', '#a5201f', 'panel', '#efe4c6', '#7a1f1f')],
    Glenfiddich: [
        look('tapered', 'foil', '#33513a', 'strip', '#f2ecd8', '#33513a', '#dba544'),
        {
            'Glenfiddich 14 Year Bourbon Barrel Reserve': { topColor: '#24457a', ink: '#24457a' },
            'Glenfiddich 15 Year Solera': { topColor: '#6d3a55', ink: '#6d3a55', whiskey: amber },
            'Glenfiddich 18 Year': { topColor: '#26262a', paper: '#26262a', ink: '#d9b566', whiskey: amber },
            'Glenfiddich 21 Year Gran Reserva': {
                topColor: '#7a1f2c',
                paper: '#7a1f2c',
                ink: '#f0d9b0',
                whiskey: dark,
            },
        },
    ],
    Glengoyne: [look('tall', 'foil', '#26352f', 'full', '#f0ead8', '#1f3a4a', '#e0b04c')],
    Glenkinchie: [look('round', 'cork', '#7a2a3a', 'band', '#efe6cc', '#5a3a24', '#e6b84c')],
    Glenmorangie: [
        look('long', 'foil', '#e58a35', 'strip', '#e58a35', white, '#e0a83c'),
        {
            'Glenmorangie 18 Year': { topColor: '#8a6a34', paper: '#efe0b8', ink: '#5a3a14' },
            'Glenmorangie Quinta Ruban': { topColor: '#4f9a6a', paper: '#4f9a6a', whiskey: '#b5481f' },
            'Glenmorangie Signet': { topColor: '#1d1d20', paper: '#1d1d20', ink: gold, whiskey: '#3a1a10' },
        },
    ],
    "Grant's": [look('tapered', 'cap', '#1d2a44', 'panel', '#efe6d2', '#7a1f1f', pale)],
    'Highland Park': [
        look('flask', 'cork', '#1d1d20', 'band', '#1d1d20', '#e6dcc4'),
        { 'Highland Park 18 Year': { ink: gold, whiskey: dark } },
    ],
    'J&B': [look('tall', 'cap', '#a5201f', 'band', '#f0c933', '#a5201f', '#2f5a35')],
    'Johnnie Walker': [
        look('square', 'cap', '#1d1d20', 'slanted', '#1d1d20', '#e6c877'),
        {
            'Johnnie Walker Red Label': { topColor: '#b9202a', paper: '#b9202a', ink: white, whiskey: pale },
            'Johnnie Walker Double Black': { paper: '#1d1d20', ink: silver, whiskey: '#4b3a30' },
            'Johnnie Walker Green Label': { topColor: '#24563b', paper: '#24563b' },
            'Johnnie Walker Gold Label Reserve': { topColor: '#d5ad45', paper: '#d9b04c', ink: black, whiskey: pale },
            'Johnnie Walker 18 Year': { topColor: '#a5792c', paper: '#c49a45', ink: black },
            'Johnnie Walker Blue Label': { topColor: '#24408a', paper: '#24408a', whiskey: '#5a7f8a' },
        },
    ],
    Jura: [look('faceted', 'cork', '#26262a', 'band', '#efe6d2', '#26262a', pale)],
    Kilchoman: [
        look('dumpy', 'foil', '#24508f', 'panel', '#24508f', white, '#e6c36a'),
        { 'Kilchoman Sanaig': { topColor: '#7a2430', paper: '#7a2430', whiskey: amber } },
    ],
    Lagavulin: [
        look('tall', 'foil', '#7a1f1f', 'panel', '#efe0b0', '#5a3a14', '#4b4a1f'),
        {
            'Lagavulin 8 Year': { topColor: '#33513a', paper: '#e6e2c8', ink: '#33513a' },
            'Lagavulin Offerman Edition': { topColor: '#26262a', ink: black },
        },
    ],
    Laphroaig: [
        look('tall', 'foil', white, 'band', white, '#1f5c3d', greenGlass),
        {
            'Laphroaig 10 Year Cask Strength': { topColor: '#a5342a', ink: '#a5342a' },
            'Laphroaig Quarter Cask': { topColor: '#cfc3a5', paper: '#e6dcc0' },
        },
    ],
    Ledaig: [look('dumpy', 'foil', '#26262a', 'panel', '#33383d', '#d9d2c0', greenGlass)],
    'Loch Lomond': [look('squat', 'cork', '#26262a', 'panel', white, '#33485a', pale)],
    'Monkey Shoulder': [look('dumpy', 'cork', '#5a5550', 'band', '#e6d6ae', black)],
    Mortlach: [look('square', 'cork', '#cfd2d2', 'panel', '#24427a', '#f0e6cc')],
    'Naked Malt': [look('squat', 'cork', '#26262a', 'printed', white, '#fbe6bd', '#8d3a1b')],
    Oban: [look('flask', 'cork', '#26262a', 'panel', '#f0ead0', '#33485a', pale)],
    'Old Pulteney': [look('pot-still', 'foil', '#24457a', 'strip', '#24457a', '#efe0b0', pale)],
    'Port Charlotte': [look('dumpy', 'cap', '#26262a', 'printed', white, '#e3c84c', '#3d423d')],
    'Royal Salute': [look('flask', 'ball', gold, 'oval', gold, '#24408a', '#24408a')],
    Speyburn: [look('tall', 'foil', '#24457a', 'panel', '#efe8d2', '#24457a', '#e0b04c')],
    Talisker: [
        look('dumpy', 'foil', '#26262a', 'panel', '#f0ead8', '#24427a'),
        { 'Talisker Storm': { paper: '#33485a', ink: white } },
    ],
    Tamdhu: [look('faceted', 'cork', '#26262a', 'strip', '#efe6cc', '#5a3a1c')],
    'The Dalmore': [
        look('squat', 'foil', '#1d1d20', 'strip', '#e6dcc4', '#33302e'),
        {
            'The Dalmore 15 Year': { paper: '#c49a45', whiskey: dark },
            'The Dalmore 18 Year': { paper: '#33302e', ink: silver, whiskey: dark },
            'The Dalmore King Alexander III': { topColor: '#b9bcc0', paper: '#6d1f2c', ink: '#f0d9b0', whiskey: dark },
        },
    ],
    'The Famous Grouse': [look('tall', 'cap', '#7a1f1f', 'panel', '#f0e6cc', '#8a1f1f', pale)],
    'The GlenAllachie': [
        look('dumpy', 'cork', '#1d1d20', 'panel', '#33508a', white, dark),
        { 'The GlenAllachie 10 Year Cask Strength': { paper: '#a5342a' } },
    ],
    'The GlenDronach': [
        look('tall', 'foil', '#7a1f2c', 'panel', '#7a1f2c', '#efd9b0', '#a5481a'),
        {
            'The GlenDronach 15 Year Revival': { topColor: '#4b2a5a', paper: '#4b2a5a', whiskey: dark },
            'The GlenDronach 18 Year Allardice': { topColor: '#1f3a4a', paper: '#1f3a4a', whiskey: dark },
            'The GlenDronach 21 Year Parliament': { topColor: '#26352f', paper: '#26352f', whiskey: '#54200d' },
        },
    ],
    'The Glenlivet': [
        look('tall', 'foil', '#2f7f74', 'panel', '#f2ecd8', '#2f7f74', '#dba544'),
        {
            'The Glenlivet 14 Year Cognac Cask': { topColor: '#5a3a7a', ink: '#5a3a7a' },
            'The Glenlivet 15 Year French Oak': { topColor: '#8a1f2c', ink: '#8a1f2c' },
            'The Glenlivet 18 Year': { topColor: '#33302e', ink: '#6b4a1c', whiskey: amber },
            'The Glenlivet 21 Year': { topColor: '#26262a', paper: '#26262a', ink: gold, whiskey: amber },
            'The Glenlivet Caribbean Reserve': { topColor: '#e0a03c', ink: '#c0562a' },
            "The Glenlivet Founder's Reserve": { topColor: '#24457a', ink: '#24457a' },
        },
    ],
    'The Macallan': [
        look('tapered', 'foil', '#1d2a44', 'panel', '#f4efe2', '#1d2a44'),
        {
            'The Macallan 12 Year Sherry Oak': { topColor: '#a5201f', ink: '#a5201f' },
            'The Macallan 15 Year Double Cask': { topColor: '#24508f', ink: '#24508f' },
            'The Macallan 18 Year Double Cask': { whiskey: dark },
            'The Macallan 18 Year Sherry Oak': { topColor: '#7a1f1f', ink: '#7a1f1f', whiskey: '#7d2b10' },
            'The Macallan Rare Cask': {
                shape: 'faceted',
                top: 'cork',
                topColor: '#7a1f1f',
                label: 'strip',
                ink: '#7a1f1f',
                whiskey: '#7d2b10',
            },
        },
    ],
    'The Singleton': [look('flask', 'foil', '#2f6f86', 'strip', '#efe8d2', '#2f6f86', '#6f8f86')],
    Tobermory: [look('dumpy', 'foil', '#24563b', 'panel', '#e9e6d2', '#24563b', '#5f7a3a')],
    Tomatin: [look('squat', 'cork', '#26262a', 'strip', '#e9e2cf', '#7a2a1c', pale)],
    Tullibardine: [look('dumpy', 'cork', '#7a2430', 'panel', white, '#7a2430')],
};
