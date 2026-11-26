# VEC Online Viewer — Generators

WorldWideView Rust data-source package for `arcgis.9d3c5518da8f.l0`.

ArcGIS FeatureServer layer 'Generators' from 'VEC_Online_Viewer'. Map contains VEC's plant assets and generation constraints on VEC's transmission, substation and distribution assets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d3c5518da8f4120966c746b4fbb3053
- Service: https://services6.arcgis.com/xcyrEMQ4nxKC9P7Y/arcgis/rest/services/VEC_Online_Viewer/FeatureServer
- Layer: `Generators` (`esriGeometryPoint`)
- Owner: `VecIT_Arc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
