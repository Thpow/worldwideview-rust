# Scheme Data — Anicuts

WorldWideView Rust data-source package for `arcgis.a9bc91c0ebc1.l0`.

ArcGIS FeatureServer layer 'Anicuts' from 'Scheme Data'. This geospatial dataset contains reservoir information for Sri Lanka. The dataset was developed to support water resources management, irrigation planning, drought monitoring, flood management, and decision-making processes within the Irrigation Department. The layer provides spatial representation of reservoirs together with associated attribute i

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9bc91c0ebc14912b6f9410e02370577
- Service: https://services3.arcgis.com/J7ZFXmR8rSmQ3FGf/arcgis/rest/services/Scheme_Data_2/FeatureServer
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
