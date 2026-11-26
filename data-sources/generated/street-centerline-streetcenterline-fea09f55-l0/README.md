# Street Centerline (delcoa)

WorldWideView Rust data-source package for `arcgis.fea09f55972d.l0`.

ArcGIS FeatureServer layer 'StreetCenterline' from 'Street Centerline'. The State of Ohio Location Based Response System (LBRS) Street_Centerlines depict center of pavement of public and private roads within Delaware County. Address Range data was developed from data collected by field observation of existing address locations and by adding addresses using building permit information. Both versions of this layer are av

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fea09f55972d403c9a038aaa16fb8f85
- Service: https://services2.arcgis.com/ziXVKVy3BiopMCCU/arcgis/rest/services/Street_Centerline/FeatureServer
- Layer: `StreetCenterline` (`esriGeometryPolyline`)
- Owner: `delcoa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
