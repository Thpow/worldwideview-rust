# Electrical Damage RSF — Electric Damages

WorldWideView Rust data-source package for `arcgis.1a241fc9751f.l1`.

ArcGIS FeatureServer layer 'Electric_Damages' from 'ElectricalDamage_RSF'. Map depicts electrical grid damage incurred during the 2018 Crazy Horse wildfire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a241fc9751f4ae5bc1737f9d7f3cb85
- Service: https://services8.arcgis.com/KciNm1Iv5DgViAnE/arcgis/rest/services/ElectricalDamage_RSF/FeatureServer
- Layer: `Electric_Damages` (`esriGeometryPolygon`)
- Owner: `PMAIXX`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
