# Ecosystems Data — Swallowtail

WorldWideView Rust data-source package for `arcgis.a401f2e68df1.l0`.

ArcGIS FeatureServer layer 'Swallowtail' from 'Ecosystems Data'. The data collated here is an inventory of data obtained from the NEPA's Environmental Management and Conservation Division.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a401f2e68df14b03942f373604537965
- Service: https://services6.arcgis.com/3R3y1KXaPJ9BFnsU/arcgis/rest/services/Ecosystems_Data/FeatureServer
- Layer: `Swallowtail` (`esriGeometryPoint`)
- Owner: `nepaportal_GOJ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
