# AK Wildland Fire Protection Agencies — Fire Management Zones

WorldWideView Rust data-source package for `arcgis.a5984891bf97.l0`.

ArcGIS FeatureServer layer 'Fire_Management_Zones' from 'AK Wildland Fire Protection Agencies'. Supplemental data for Alaska Wildland Fire Information web applications and web maps, Alaska Wildland Fire Protection Agencies (aka Fire Management Zones).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5984891bf9740fb8379b52f6be84ee9
- Service: https://services1.arcgis.com/KbxwQRRfWyEYLgp4/arcgis/rest/services/AK_WildlandFire_Protection_Responsibility/FeatureServer
- Layer: `Fire_Management_Zones` (`esriGeometryPolygon`)
- Owner: `jljenkins@blm.gov_BLM_EGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
