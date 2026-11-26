# California Counties

WorldWideView Rust data-source package for `arcgis.01da50743920.l0`.

ArcGIS FeatureServer layer 'California Counties' from 'CaliforniaCounties'. California Counties

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01da50743920455ab13e546e1f08160a
- Service: https://services.arcgis.com/UHg8l1wC48WQyDSO/arcgis/rest/services/CaliforniaCounties/FeatureServer
- Layer: `California Counties` (`esriGeometryPolygon`)
- Owner: `EDC_EDWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
