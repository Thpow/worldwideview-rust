# Severe Weather Education Classes — survey

WorldWideView Rust data-source package for `arcgis.64fbf910f276.l0`.

ArcGIS FeatureServer layer 'survey' from 'Severe Weather Education Classes'. This layer contains upcoming Severe Weather Education Classes hosted by NWS Fort Worth. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64fbf910f2764141b553c27056c82026
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2025_SKYWARN_Classes_(View_Only)/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `NWS.FWD_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
