# Sewer_Connection: Sewer Connection

WorldWideView Rust data-source package for `arcgis.059ea22c1b98.l0`.

ArcGIS FeatureServer layer 'Sewer Connection' from 'Sewer_Connection'. This layer shows the sewerage house connections from dxf files captured from 1990 to the current year on the Gold Coast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=059ea22c1b984d5d8e40afb55753525a
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Sewer_Connection/FeatureServer
- Layer: `Sewer Connection` (`esriGeometryPolyline`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
