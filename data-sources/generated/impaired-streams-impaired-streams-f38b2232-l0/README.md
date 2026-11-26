# Impaired Streams

WorldWideView Rust data-source package for `arcgis.f38b22323b02.l0`.

ArcGIS FeatureServer layer 'Impaired Streams' from 'Impaired Streams'. The lines in this layer depict rivers and streams crossing through the City of Johns Creek, GA that have been listed on the 305(b)/303(d) impaired streams list. Polygons in this layer show the 1 mile buffer of selected impaired streams within their respective watershed. This data was last updated in 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f38b22323b02497eaff3b51bd72fa0d8
- Service: https://services1.arcgis.com/bqfNVPUK3HOnCFmA/arcgis/rest/services/Impaired_Streams/FeatureServer
- Layer: `Impaired Streams` (`esriGeometryPolyline`)
- Owner: `JohnsCreekGA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
