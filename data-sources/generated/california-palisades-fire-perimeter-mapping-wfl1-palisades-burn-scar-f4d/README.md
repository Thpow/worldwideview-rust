# California Palisades Fire Perimeter Mapping — Palisades Burn Scar

WorldWideView Rust data-source package for `arcgis.f4d29bedaa94.l0`.

ArcGIS FeatureServer layer 'Palisades_Burn_Scar' from 'California Palisades Fire Perimeter Mapping_WFL1'. Class project working on Landsat Imaging and custom band combinations to look at different aspects of the environment. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f4d29bedaa9440bf9cc54c8a933093e5
- Service: https://services.arcgis.com/u2lwe9zFvnPuAwZs/arcgis/rest/services/California_Palisades_Fire_Perimeter_Mapping_WFL1/FeatureServer
- Layer: `Palisades_Burn_Scar` (`esriGeometryPolygon`)
- Owner: `sas2237_NAU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
