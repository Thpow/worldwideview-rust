# Disturbed Lands View — Disturbed Lands WM

WorldWideView Rust data-source package for `arcgis.49b70c601219.l0`.

ArcGIS FeatureServer layer 'Disturbed_Lands_WM' from 'Disturbed Lands View'. This polygon feature layer displays Disturbed Lands of Tallahassee and Leon County, Florida. The content included in this layer was initialy provided by Florida Department of Environmental Protection (FDEP). It has been augmented by TLCGIS Staff.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49b70c601219467aa3723bf27fe83b15
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/Disturbed_Lands_View/FeatureServer
- Layer: `Disturbed_Lands_WM` (`esriGeometryPolygon`)
- Owner: `curtisma_tlcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
