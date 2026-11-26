# Coral Habitat Area of Particular Concern (HAPC) - Gulf of America (formerly Gulf of Mexico)

WorldWideView Rust data-source package for `arcgis.02b0b72ae0a0.l0`.

ArcGIS FeatureServer layer 'CoralHAPC' from 'Coral Habitat Area of Particular Concern (HAPC) - Gulf of America (formerly Gulf of Mexico)'. A HAPC (Habitat Area of Particular Concern) provides an extremely important ecological function or are especially vulnerable to degradation. This map shows the current HAPC areas in the Gulf of America (formerly Gulf of Mexico) Region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02b0b72ae0a04076bbddd54446e879db
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/CoralHAPC/FeatureServer
- Layer: `CoralHAPC` (`esriGeometryPolygon`)
- Owner: `nccos_msp_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
