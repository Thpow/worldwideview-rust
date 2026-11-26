# Community Agreements in Manitoba — Community Agreements

WorldWideView Rust data-source package for `arcgis.7f9fe4866553.l0`.

ArcGIS FeatureServer layer 'Community_Agreements' from 'Community Agreements in Manitoba'. This polygon dataset represents Crown land parcels contained within flood compensation/settlement agreements with certain Northern Affairs communities, excluding First Nations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f9fe48665534942b62503abaad39e29
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Community_Agreements_MB/FeatureServer
- Layer: `Community_Agreements` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
