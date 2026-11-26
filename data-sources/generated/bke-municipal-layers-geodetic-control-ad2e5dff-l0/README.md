# BKE Municipal Layers — Geodetic Control

WorldWideView Rust data-source package for `arcgis.ad2e5dff2013.l0`.

ArcGIS FeatureServer layer 'Geodetic_Control' from 'BKE_Municipal_Layers'. AAA Survey Layers for Baker City Municipal Airport

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad2e5dff2013485f8bd7c33d0e6e40b9
- Service: https://services5.arcgis.com/k6rZTDGNZ7Srk5IB/arcgis/rest/services/BKE_Municipal_Layers/FeatureServer
- Layer: `Geodetic_Control` (`esriGeometryPoint`)
- Owner: `GDA_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
