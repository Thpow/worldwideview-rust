# Essential Fish Habitat — EFH

WorldWideView Rust data-source package for `arcgis.b2404d6c6ab9.l0`.

ArcGIS FeatureServer layer 'EFH' from 'Essential Fish Habitat'. This dataset contains Essential Fish Habitat boundaries for managed species used in the EFH Mapper, along with supporting habitat and reference attributes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2404d6c6ab94621a3fda10c96f51588
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/EFH/FeatureServer
- Layer: `EFH` (`esriGeometryPolygon`)
- Owner: `renee.eaton_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
