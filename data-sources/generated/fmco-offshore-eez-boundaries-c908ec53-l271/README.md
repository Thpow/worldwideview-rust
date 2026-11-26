# FMCO Offshore — EEZ Boundaries

WorldWideView Rust data-source package for `arcgis.c908ec53dd4a.l271`.

ArcGIS FeatureServer layer 'EEZ Boundaries' from 'FMCO Offshore'. Online version of the annual Fisheries Management Chart

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c908ec53dd4a4b3ca08c51abeae0f37d
- Service: https://services3.arcgis.com/uriU7qOAwPJ7QHJ9/arcgis/rest/services/Fisheries_Management_Chart_Online/FeatureServer
- Layer: `EEZ Boundaries` (`esriGeometryPolyline`)
- Owner: `dallaghan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
