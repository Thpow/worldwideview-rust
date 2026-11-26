# Water Service CCNs

WorldWideView Rust data-source package for `arcgis.945cecc15098.l0`.

ArcGIS FeatureServer layer 'Water_Service_CCNs' from 'Water Service CCNs'. This dataset is used by PUCT's Water Utility Regulation Division to maintain a current spatial inventory of all CCNs. This information is used by state and local governmental agencies, water and sewer utility service purveyors, and the public. This layer shows the official water CCN service areas that have been designated by the PUCT. All CCNs go t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=945cecc1509845ee8b0428da5303269b
- Service: https://services6.arcgis.com/wHtOhDQeUxQY5fQy/arcgis/rest/services/Water_Service_CCNs/FeatureServer
- Layer: `Water_Service_CCNs` (`esriGeometryPolygon`)
- Owner: `ipatrick_Granbury_Tx`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
