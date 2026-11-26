# mwo boundaries — contested borders

WorldWideView Rust data-source package for `arcgis.dbe4a26c0980.l0`.

ArcGIS FeatureServer layer 'contested_borders' from 'mwo_boundaries'. Country boundaries and MedWet sites. Data for the observatory’s entry map. EPSG 4326

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbe4a26c098042f58614cd6d69a1e388
- Service: https://services5.arcgis.com/CbSEsc4difKZJm2n/arcgis/rest/services/mwo_boundaries/FeatureServer
- Layer: `contested_borders` (`esriGeometryPolyline`)
- Owner: `cretois_tdv`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
