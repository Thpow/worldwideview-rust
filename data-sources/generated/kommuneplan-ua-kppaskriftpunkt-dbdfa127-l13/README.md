# Kommuneplan UA — Kp Paskrift Punkt (origo admin.Innlands GIS)

WorldWideView Rust data-source package for `arcgis.dbdfa1273386.l13`.

ArcGIS FeatureServer layer 'KpPaskriftPunkt' from 'Kommuneplan_UA'. Feature service med plandata

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbdfa1273386438c9f61c6bbd0882d1d
- Service: https://services-eu1.arcgis.com/OVWgnXQuWsu1GfFG/arcgis/rest/services/Kommuneplan_UA/FeatureServer
- Layer: `KpPaskriftPunkt` (`esriGeometryPoint`)
- Owner: `origo_admin.InnlandsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
