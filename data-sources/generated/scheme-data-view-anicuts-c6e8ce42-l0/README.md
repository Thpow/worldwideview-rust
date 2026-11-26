# Scheme Data view — Anicuts

WorldWideView Rust data-source package for `arcgis.c6e8ce42b2e0.l0`.

ArcGIS FeatureServer layer 'Anicuts' from 'Scheme Data view'. This geospatial dataset contains information on Irrigation Schemes in Sri Lanka. The dataset was developed to support water resources management, irrigation planning, drought monitoring, flood management, and decision-making processes within the Irrigation Department. The layer provides a spatial representation of reservoirs, along with associated 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c6e8ce42b2e046e7bc470365acf883b6
- Service: https://services3.arcgis.com/J7ZFXmR8rSmQ3FGf/arcgis/rest/services/Scheme_Data_view/FeatureServer
- Layer: `Anicuts` (`esriGeometryPoint`)
- Owner: `irrigationgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
