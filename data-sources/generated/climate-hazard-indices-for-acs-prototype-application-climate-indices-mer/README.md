# Climate Hazard Indices for ACS Prototype Application — climate indices merge all

WorldWideView Rust data-source package for `arcgis.fb41fd77caa5.l0`.

ArcGIS FeatureServer layer 'climate_indices_merge_all' from 'Climate Hazard Indices for ACS Prototype Application'. Climate hazard data for use in the ACS Prototype Application and the Heath Health Risk Index maps for the website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb41fd77caa54c558c831791445fde53
- Service: https://services-ap1.arcgis.com/Xoz8Es66HpfM8jP9/arcgis/rest/services/climate_indices_all/FeatureServer
- Layer: `climate_indices_merge_all` (`esriGeometryPolygon`)
- Owner: `ACS_ServiceAccount`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
