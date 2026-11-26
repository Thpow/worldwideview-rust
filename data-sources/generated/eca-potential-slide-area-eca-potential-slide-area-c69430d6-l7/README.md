# ECA - Potential Slide Area

WorldWideView Rust data-source package for `arcgis.c69430d654e5.l7`.

ArcGIS FeatureServer layer 'ECA - Potential Slide Area' from 'ECA - Potential Slide Area'. Displays areas with potential landslides in the City of Seattle.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c69430d654e545d4aa127f85ff108af6
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Environmentally_Critical_Areas_Potential_Slide_Areas/FeatureServer
- Layer: `ECA - Potential Slide Area` (`esriGeometryPolygon`)
- Owner: `SDCI_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
