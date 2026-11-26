# InciWeb Wildfires — Incidents

WorldWideView Rust data-source package for `arcgis.bb21c6fd9394.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'InciWeb Wildfires'. Combines InciWeb RSS feed and tabular data in a single point feature layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb21c6fd93944398acacd537e44b433f
- Service: https://services.arcgis.com/THPojmskbjppDwMt/arcgis/rest/services/InciWeb_Wildfires/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `rcarril_PNM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
