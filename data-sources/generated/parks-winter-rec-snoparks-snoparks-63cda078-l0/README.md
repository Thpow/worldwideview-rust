# PARKS - Winter Rec SnoParks: SnoParks

WorldWideView Rust data-source package for `arcgis.63cda07872cd.l0`.

ArcGIS FeatureServer layer 'SnoParks' from 'PARKS - Winter Rec SnoParks'. The Winter Recreation Program manages Sno-Parks (cleared parking areas) in close proximity to groomed and backcountry trails. It provides an up‑to‑date representation of the underlying data while maintaining the integrity and security of the master dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63cda07872cd4f5b9f18ddc89ede383e
- Service: https://services5.arcgis.com/4LKAHwqnBooVDUlX/arcgis/rest/services/SnoParks_(Public)/FeatureServer
- Layer: `SnoParks` (`esriGeometryPoint`)
- Owner: `Neil.Lasley@parks.wa.gov_wa_stateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
