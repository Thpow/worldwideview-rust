# Flood — levee

WorldWideView Rust data-source package for `arcgis.25d612dac580.l0`.

ArcGIS FeatureServer layer 'levee' from 'Flood'. Flood Overlay

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25d612dac5804231b3ce427c1023bfcb
- Service: https://services.arcgis.com/xceBU1EBOYJuoBKl/arcgis/rest/services/Flood/FeatureServer
- Layer: `levee` (`esriGeometryPolyline`)
- Owner: `scott.emmett`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
