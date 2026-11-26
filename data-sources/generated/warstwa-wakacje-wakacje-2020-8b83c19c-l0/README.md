# Warstwa Wakacje — Wakacje 2020

WorldWideView Rust data-source package for `arcgis.8b83c19c5ef5.l0`.

ArcGIS FeatureServer layer 'Wakacje 2020' from 'Warstwa Wakacje'. Warstwa przedstawia dane o wypadkach śmiertelnych do mapy

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b83c19c5ef54270b1a3c540486f67a9
- Service: https://services3.arcgis.com/jVYJ0h0pa8Nrrxbs/arcgis/rest/services/Wakacje_2020/FeatureServer
- Layer: `Wakacje 2020` (`esriGeometryPoint`)
- Owner: `WOA_BRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
