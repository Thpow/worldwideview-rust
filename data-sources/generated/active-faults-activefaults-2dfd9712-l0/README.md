# Active Faults (hsnellen uagis)

WorldWideView Rust data-source package for `arcgis.2dfd9712f644.l0`.

ArcGIS FeatureServer layer 'activefaults' from 'Active Faults'. Active faults throughout Arizona. Data are derived from Pearthree (1998) and the Arizona Natural Hazards Viewer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2dfd9712f644452597fd20e02c49c5c4
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/Active_Faults/FeatureServer
- Layer: `activefaults` (`esriGeometryPolyline`)
- Owner: `hsnellen_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
