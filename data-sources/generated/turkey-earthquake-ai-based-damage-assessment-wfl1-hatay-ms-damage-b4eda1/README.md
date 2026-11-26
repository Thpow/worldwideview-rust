# Turkey Earthquake AI based Damage Assessment — hatay ms damage

WorldWideView Rust data-source package for `arcgis.b4eda1865923.l1`.

ArcGIS FeatureServer layer 'hatay_ms_damage' from 'Turkey Earthquake AI_based Damage Assessment_WFL1'. Berkeley + Defense Innovation Unit + Microsoft AI-based damage assessment of cities in Turkey. Outputs are provisional. Imagery courtesy of Maxar Open Data and Planet.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4eda18659234d9abd650ce610c91ac9
- Service: https://services2.arcgis.com/iq8zYa0SRsvIFFKz/arcgis/rest/services/Turkey_Earthquake_AI_based_Damage_Assessment_WFL1/FeatureServer
- Layer: `hatay_ms_damage` (`esriGeometryPolygon`)
- Owner: `1752408_CAL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
