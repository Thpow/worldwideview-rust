# Surrounding Counties — Site Address Points

WorldWideView Rust data-source package for `arcgis.ba724de53dc4.l1`.

ArcGIS FeatureServer layer 'Site_Address_Points' from 'Surrounding Counties'. PSAP, RCL's, and address points from bordering Counties

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba724de53dc44d4694e3174ce90e8199
- Service: https://services6.arcgis.com/yEttF5DgvxltnFwP/arcgis/rest/services/Surrounding_Counties/FeatureServer
- Layer: `Site_Address_Points` (`esriGeometryPoint`)
- Owner: `JCSO2E911`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
