// Old entry point: totalArea is called from here too.
const { totalArea } = require('./shapes');

function printTotal(shapes) {
  console.log('totalArea', totalArea(shapes));
}

module.exports = { printTotal };
