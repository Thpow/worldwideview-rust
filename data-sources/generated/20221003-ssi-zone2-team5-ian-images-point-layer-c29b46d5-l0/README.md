# Point layer (SanibelGIS)

WorldWideView Rust data-source package for `arcgis.c29b46d531ae.l0`.

ArcGIS FeatureServer layer 'Point layer' from '20221003_SSI_Zone2_Team5_Ian_Images'. Structural Safety Inspection (SSI) team damage assessment pictures taken following hurricane Ian.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c29b46d531ae411e8775c4c848ded56d
- Service: https://services7.arcgis.com/OnCt8XFWOgmkvMJE/arcgis/rest/services/20221003_SSI_Zone2_Team5_Ian_Images/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `SanibelGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
