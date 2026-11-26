# Cases current — Current Cases (Dutchess County GIS)

WorldWideView Rust data-source package for `arcgis.6f90a0afc17e.l0`.

ArcGIS FeatureServer layer 'Current Cases' from 'Cases_current'. A feature layer view used in the Community Impact Dashboard to view current case information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f90a0afc17e4f4ba0a361b87e3166ea
- Service: https://services5.arcgis.com/3i1Ytxq3CWeA9q8g/arcgis/rest/services/Cases_current/FeatureServer
- Layer: `Current Cases` (`esriGeometryPolygon`)
- Owner: `DutchessCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
