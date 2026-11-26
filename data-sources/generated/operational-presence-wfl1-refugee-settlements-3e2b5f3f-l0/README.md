# Operational presence — Refugee settlements

WorldWideView Rust data-source package for `arcgis.3e2b5f3f5127.l0`.

ArcGIS FeatureServer layer 'Refugee settlements' from 'Operational presence_WFL1'. UNHCR operation presence in Uganda

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e2b5f3f51274879b16eff3a21bdb509
- Service: https://services.arcgis.com/qovwaCdMoEzUUFzS/arcgis/rest/services/Operational_presence_WFL1/FeatureServer
- Layer: `Refugee settlements` (`esriGeometryPoint`)
- Owner: `kirungif@unhcr.org_unhcr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
