# Operating

WorldWideView Rust data-source package for `arcgis.f89bcd529828.l1`.

ArcGIS FeatureServer layer 'Operating' from 'Operating'. Areas of operating solar farms in Darlington County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f89bcd5298284f78b8fbf406a87300da
- Service: https://services5.arcgis.com/8FJikaProY6O3ncx/arcgis/rest/services/Operating/FeatureServer
- Layer: `Operating` (`esriGeometryPolygon`)
- Owner: `mpeshoff_darco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
