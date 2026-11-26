# ETC GapsAndRisk view — Community Info

WorldWideView Rust data-source package for `arcgis.164225d99415.l1`.

ArcGIS FeatureServer layer 'CommunityInfo' from 'ETC_GapsAndRisk_view'. Alaska's communities are subject to flooding, erosion, and permafrost degradation. This map contains information about which communities may be at risk and what data are missing that are needed to determine more community impacts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=164225d9941541d08c2f83e15269f280
- Service: https://services1.arcgis.com/7HDiw78fcUiM2BWn/arcgis/rest/services/ETC_GapsAndRisk_editing_1/FeatureServer
- Layer: `CommunityInfo` (`esriGeometryPoint`)
- Owner: `keith.horen@alaska.gov_SOA_DNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
