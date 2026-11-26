# Sheriff Public Safety Answering Points

WorldWideView Rust data-source package for `arcgis.f47643878509.l42`.

ArcGIS FeatureServer layer 'Sheriff Public Safety Answering Points' from 'Sheriff Public Safety Answering Points'. Boundaries of dispatch call areas - delineating where calls are routed to from emergency calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f476438785094e47835f8675f0078483
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Sheriff_Public_Safety_Answering_Points/FeatureServer
- Layer: `Sheriff Public Safety Answering Points` (`esriGeometryPolygon`)
- Owner: `lacounty_isd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
