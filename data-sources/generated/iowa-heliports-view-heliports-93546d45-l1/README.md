# Iowa Heliports View — Heliports

WorldWideView Rust data-source package for `arcgis.93546d4591c4.l1`.

ArcGIS FeatureServer layer 'Heliports' from 'Iowa Heliports View'. Heliport location data for Iowa with FAA identification and descriptive attributes for each site.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93546d4591c442599d525761e4874e2d
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/Heliports_View/FeatureServer
- Layer: `Heliports` (`esriGeometryPoint`)
- Owner: `IowaDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
