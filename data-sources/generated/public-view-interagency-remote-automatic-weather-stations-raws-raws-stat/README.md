# Public View - Interagency Remote Automatic Weather Stations (RAWS) — RAWS Stations

WorldWideView Rust data-source package for `arcgis.29185087b459.l1`.

ArcGIS FeatureServer layer 'RAWS Stations' from 'Public View - Interagency Remote Automatic Weather Stations (RAWS)'. Reflects point locations for all Remote Automatic Weather Stations (RAWS) across the country. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29185087b4594a35abe059cbdbf97ee4
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/PublicView_RAWS/FeatureServer
- Layer: `RAWS Stations` (`esriGeometryPoint`)
- Owner: `NIFC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
