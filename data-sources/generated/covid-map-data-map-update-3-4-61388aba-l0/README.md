# COVID Map Data — Map Update 3 4

WorldWideView Rust data-source package for `arcgis.61388aba8769.l0`.

ArcGIS FeatureServer layer 'Map_Update_3_4' from 'COVID_Map_Data'. Biweekly data update for the sewershed map on the SARS-CoV-2 Wastewater Dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61388aba87694f14a093e025af59ff29
- Service: https://services.arcgis.com/3xOwF6p0r7IHIjfn/arcgis/rest/services/Map_Update_3_4/FeatureServer
- Layer: `Map_Update_3_4` (`esriGeometryPolygon`)
- Owner: `okla0002_uok`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
