# BLM Natl Sheep and Goat Billed Grazing Allotments — BLM RAS Billed Allots Pasts uni

WorldWideView Rust data-source package for `arcgis.efec425deece.l3`.

ArcGIS FeatureServer layer 'BLM_RAS_Billed_Allots_Pasts_uni' from 'BLM Natl Sheep and Goat Billed Grazing Allotments'. The 2025 Grazing Bills (Billed) grazing allotments for Sheep/Goat were assembled by matching two different data sources: 1. GIS data, from BLM pastures and allotments grazing polygons, downloaded from the Geospatial Gateway in April 2025. 2. RAS tables with data for allotments and pastures billed by lease or permit for sheep/goats only as of April 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=efec425deece42eb8a1c0ba37a79d9d4
- Service: https://services1.arcgis.com/KbxwQRRfWyEYLgp4/arcgis/rest/services/BLM_Natl_Sheep_and_Goat_Billed_Grazing_Allotments/FeatureServer
- Layer: `BLM_RAS_Billed_Allots_Pasts_uni` (`esriGeometryPolygon`)
- Owner: `blm_arcgis_hub_natl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
