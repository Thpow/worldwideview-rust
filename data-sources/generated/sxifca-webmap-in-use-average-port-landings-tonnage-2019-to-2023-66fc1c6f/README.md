# SxIFCA WebMap In Use

WorldWideView Rust data-source package for `arcgis.66fc1c6f7ee6.l47`.

ArcGIS FeatureServer layer 'Average Port Landings Tonnage 2019 to 2023' from 'SxIFCA_WebMap_In_Use'. An interactive map showcasing Sussex IFCA’s spatial data. Includes non-authorititative spatial extents for marine protected areas, byelaws, habitat, ecosystem services, port landings, and more. For access to the data, visit https://www.sussex-ifca.gov.uk/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66fc1c6f7ee64ff398b056da877a505b
- Service: https://services1.arcgis.com/3D9QDp4SUoPhCXHC/arcgis/rest/services/IFCA_Map_v3_WFL1/FeatureServer
- Layer: `Average Port Landings Tonnage 2019 to 2023` (`esriGeometryPoint`)
- Owner: `SussexIFCA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
