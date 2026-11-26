# PPNC Downwind Areas — Hysplit Points

WorldWideView Rust data-source package for `arcgis.82cb3ae6ce23.l0`.

ArcGIS FeatureServer layer 'Hysplit_Points' from 'PPNC Downwind Areas'. Areas downwind of eGRID 2022 power plants according to HYSPLIT 2021 emission modeling.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82cb3ae6ce234f7b9596e84d92fb3076
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/HYSPLIT_Downwind/FeatureServer
- Layer: `Hysplit_Points` (`esriGeometryPoint`)
- Owner: `wrenner.rylee_EPAEXT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
