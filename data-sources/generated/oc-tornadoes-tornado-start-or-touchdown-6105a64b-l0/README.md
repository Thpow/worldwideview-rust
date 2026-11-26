# OC Tornadoes — Tornado Start or Touchdown

WorldWideView Rust data-source package for `arcgis.6105a64b8562.l0`.

ArcGIS FeatureServer layer 'Tornado Start or Touchdown' from 'OC Tornadoes'. Tornado paths and starting/touchdown points in Oakland County, Michigan circa 1953-2015. Data provided by NOAA, OCIT, and Matt Malone of Farmington Hills GIS. Originally published with the April 2017 Map of the Month: Tornadoes in Oakland County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6105a64b85624b2da027eded3481dd05
- Service: https://services1.arcgis.com/GE4Idg9FL97XBa3P/arcgis/rest/services/OC_Tornadoes_WFL1/FeatureServer
- Layer: `Tornado Start or Touchdown` (`esriGeometryPoint`)
- Owner: `OCAGOAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
