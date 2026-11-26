# Navaid Service Buffers

WorldWideView Rust data-source package for `arcgis.3c82af332604.l1`.

ArcGIS FeatureServer layer 'Service Buffers' from 'NAVAID Service Buffers'. Polygon layer of navigational aid (NAVAID) service buffers covering Minnesota including VHF Omnidirectional Range (VOR), Distance Measuring Equipment (DME), Tactical Air Navigation System (TACAN), and VORTAC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c82af3326044021b05ada3d0c2b35bd
- Service: https://services.arcgis.com/qWbGMYB49y8mLbRt/arcgis/rest/services/NAVAID_Service_Buffers_(Public_View)/FeatureServer
- Layer: `Service Buffers` (`esriGeometryPolygon`)
- Owner: `damir.hrnjez_mndot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
