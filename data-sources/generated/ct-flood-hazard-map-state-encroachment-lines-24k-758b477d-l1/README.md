# CT Flood Hazard Map — State Encroachment Lines 24k

WorldWideView Rust data-source package for `arcgis.758b477dc4ea.l1`.

ArcGIS FeatureServer layer 'State Encroachment Lines 24k' from 'CT Flood Hazard Map'. The FIRM is the basis for floodplain management, mitigation, and insurance activities for the National Flood Insurance Program (NFIP).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=758b477dc4ea4d6eb72ab0f68304a6da
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/CT_Flood_Hazard_Map/FeatureServer
- Layer: `State Encroachment Lines 24k` (`esriGeometryPolyline`)
- Owner: `deepgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
