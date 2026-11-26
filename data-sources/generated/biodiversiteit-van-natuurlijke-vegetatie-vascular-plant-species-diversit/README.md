# Biodiversiteit van natuurlijke vegetatie — Vascular Plant Species Diversity

WorldWideView Rust data-source package for `arcgis.883d0396725e.l0`.

ArcGIS FeatureServer layer 'Vascular_Plant_Species_Diversity' from 'Biodiversiteit van natuurlijke vegetatie'. Species richness of vascular plants, plotted as a world density surface. Based on some 1,400 literature records.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=883d0396725e4587aaf891f7dcc9d202
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/EnviroSci_Biodiversity_VascularPlantDiversity_features/FeatureServer
- Layer: `Vascular_Plant_Species_Diversity` (`esriGeometryPolygon`)
- Owner: `Favie002_uni_utrecht`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
