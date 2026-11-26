# トンネル - 全国道路施設点検データベース (国土交通DPF) — rsdb tunnel points

WorldWideView Rust data-source package for `arcgis.c736938138d4.l0`.

ArcGIS FeatureServer layer 'rsdb_tunnel_points' from 'トンネル - 全国道路施設点検データベース (国土交通DPF)'. 国土交通DPFの「トンネル」データセットです。

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c736938138d44d448114af01a4ed941c
- Service: https://services8.arcgis.com/7WU6MyYwq0ewt100/arcgis/rest/services/rsdb_tunnel/FeatureServer
- Layer: `rsdb_tunnel_points` (`esriGeometryPoint`)
- Owner: `mlit_tec01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
