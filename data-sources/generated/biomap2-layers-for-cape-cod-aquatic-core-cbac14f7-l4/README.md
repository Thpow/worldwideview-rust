# BioMap2 layers for Cape Cod — Aquatic Core

WorldWideView Rust data-source package for `arcgis.cbac14f7e225.l4`.

ArcGIS FeatureServer layer 'Aquatic Core' from 'BioMap2 layers for Cape Cod'. BioMap2 guides strategic biodiversity conservation by highlighting the areas most critical for ensuring the long-term persistence of rare and other native species. It includes core habitats and critical natural landscapes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbac14f7e22549ee9c51246fbd870065
- Service: https://services.arcgis.com/HeiWxRQNLtkQbSSQ/arcgis/rest/services/BioMap2/FeatureServer
- Layer: `Aquatic Core` (`esriGeometryPolygon`)
- Owner: `jmora_APCC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
