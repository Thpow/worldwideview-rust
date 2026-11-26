# Global Fishing Activity (Global Fishing Watch)

WorldWideView Rust data-source package for `arcgis.38181526f943.l0`.

ArcGIS FeatureServer layer 'fishing_events_20230521_onwards' from 'Global Fishing Activity (Global Fishing Watch)'. Global dataset of automatic identification system (AIS)-based apparent fishing effort, fishing vessel events including fishing, encounters, loitering and port-visits. Updated every hour, with a 72-hour lag.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38181526f9434ea08bd59f3edca29ece
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/gfw_4wings_7days_view/FeatureServer
- Layer: `fishing_events_20230521_onwards` (`esriGeometryPoint`)
- Owner: `sdgs.today`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
