# FAA Airspace

WorldWideView Rust data-source package for `arcgis.3fd2bf358726.l0`.

ArcGIS FeatureServer layer 'FAA_Airspace' from 'FAA Airspace'. FAA Airspace

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fd2bf3587264dcdb9a16912c1e0a078
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/FAA_Airspace/FeatureServer
- Layer: `FAA_Airspace` (`esriGeometryPolygon`)
- Owner: `mbeaver1_UofMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
