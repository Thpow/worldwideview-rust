# NMTC Tracts

WorldWideView Rust data-source package for `arcgis.0a8cad431354.l0`.

ArcGIS FeatureServer layer 'NMTC_Tracts' from 'NMTC_Tracts'. NMTC Sept 2023. Source https://www.novoco.com/resource-centers/new-markets-tax-credits/data-tables

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a8cad4313544e5a9277b16a6f55dd45
- Service: https://services6.arcgis.com/03MR8HUhdfOictmm/arcgis/rest/services/NMTC_Tracts/FeatureServer
- Layer: `NMTC_Tracts` (`esriGeometryPolygon`)
- Owner: `gis_EDPAadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
