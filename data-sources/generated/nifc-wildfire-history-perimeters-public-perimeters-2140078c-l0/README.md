# NIFC Wildfire History Perimeters Public — Perimeters

WorldWideView Rust data-source package for `arcgis.2140078c5971.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'NIFC Wildfire History Perimeters Public'. Current and Historical Wildfire Perimeters for all reported wildland fires in the United States. This data set is an ongoing project and as such, may be incomplete. Data Source: NIFC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2140078c59714858b67feb33df4bc69e
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `egis.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
