# Pacific salmon EFH — westcoast salmon efh

WorldWideView Rust data-source package for `arcgis.38560c27996b.l0`.

ArcGIS FeatureServer layer 'westcoast_salmon_efh' from 'Pacific_salmon_EFH'. This file represents salmon freshwater and estuarine essential fish habitat (EFH) for the Pacific Coast Salmon. Congress, through the Magnuson-Stevens Act, defined EFH as "those waters and substrate necessary to fish for spawning, breeding, feeding, or growth to maturity." This dataset follows the federal codification of delineating EFH using 4th f

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38560c27996b4a37ae1c4f52241b0d50
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Pacific_salmon_efh/FeatureServer
- Layer: `westcoast_salmon_efh` (`esriGeometryPolygon`)
- Owner: `renee.eaton_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
