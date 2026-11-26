# Biodiversity Hotspots — Biodiversity Hotspots 2016

WorldWideView Rust data-source package for `arcgis.8d1f1f9b864e.l0`.

ArcGIS FeatureServer layer 'Biodiversity_Hotspots_2016' from 'Biodiversity Hotspots'. The 36 global biodiversity hotspots (highly threatened biogeographic regions with high-biodiversity endemism), as defined by Mittermeier et al. (2011) and updated by Conservation International and partners in 2016. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d1f1f9b864e487b82fa9afe62cf63e9
- Service: https://services.arcgis.com/bL1WyMoaiBW4etad/arcgis/rest/services/Biodiversity_Hotspots_2016/FeatureServer
- Layer: `Biodiversity_Hotspots_2016` (`esriGeometryPolygon`)
- Owner: `CI_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
