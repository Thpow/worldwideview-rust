# East Airports

WorldWideView Rust data-source package for `arcgis.e1bc58934ea8.l0`.

ArcGIS FeatureServer layer 'EastAirports' from 'Airports'. Aircraft landing areas along the east coast

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1bc58934ea84bf9bbc6c4c9a0729aba
- Service: https://services1.arcgis.com/OoHBsnqevYljcMGr/arcgis/rest/services/Airports/FeatureServer
- Layer: `EastAirports` (`esriGeometryPoint`)
- Owner: `VCWEArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
