# Resolve Ecoregions and Biomes — Biomes and Ecoregions 2017

WorldWideView Rust data-source package for `arcgis.37ea320eebb6.l0`.

ArcGIS FeatureServer layer 'Biomes and Ecoregions 2017' from 'RESOLVE Ecoregions and Biomes'. The RESOLVE Ecoregions dataset, updated in 2017, offers a depiction of the 846 global terrestrial ecoregions that represent our living planet. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37ea320eebb647c6838c23f72abae5ef
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Resolve_Ecoregions/FeatureServer
- Layer: `Biomes and Ecoregions 2017` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
