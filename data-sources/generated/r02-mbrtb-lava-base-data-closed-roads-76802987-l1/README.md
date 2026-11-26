# R02 MBRTB LaVA Base Data — Closed Roads

WorldWideView Rust data-source package for `arcgis.768029870631.l1`.

ArcGIS FeatureServer layer 'Closed Roads' from 'R02 MBRTB LaVA Base Data'. Final Landscape Vegetation Analysis (LaVA) planning data used in the LaVA Web Experience and feedback applications. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7680298706314d7e9c2a952ef967d86f
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/LaVA_Final/FeatureServer
- Layer: `Closed Roads` (`esriGeometryPolyline`)
- Owner: `USFSRegion02`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
