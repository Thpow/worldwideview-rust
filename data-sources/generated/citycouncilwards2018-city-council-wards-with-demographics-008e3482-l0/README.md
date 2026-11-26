# City Council Wards2018 — City Council Wards with Demographics

WorldWideView Rust data-source package for `arcgis.008e348228e3.l0`.

ArcGIS FeatureServer layer 'City_Council_Wards_with_Demographics' from 'CityCouncilWards2018'. Feature service containing City Council boundaries and 2010 Census information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=008e348228e34e2a9ad5325ce60a21df
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/Wards2018/FeatureServer
- Layer: `City_Council_Wards_with_Demographics` (`esriGeometryPolygon`)
- Owner: `City_of_Minneapolis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
