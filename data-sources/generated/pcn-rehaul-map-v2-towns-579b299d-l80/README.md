# PCN Rehaul Map — Towns

WorldWideView Rust data-source package for `arcgis.579b299da467.l80`.

ArcGIS FeatureServer layer 'Towns' from 'PCN Rehaul Map v2'. Full ER PCN map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=579b299da46748ada1339f317310182a
- Service: https://services6.arcgis.com/Qptn479QktK11k72/arcgis/rest/services/PCN_Rehaul_Map_v2/FeatureServer
- Layer: `Towns` (`esriGeometryPoint`)
- Owner: `michael.ward_eastriding3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
