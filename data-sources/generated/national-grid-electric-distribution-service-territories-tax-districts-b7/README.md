# National Grid Electric Distribution Service Territories — Tax Districts

WorldWideView Rust data-source package for `arcgis.b7ef41a22322.l0`.

ArcGIS FeatureServer layer 'Tax_Districts' from 'National Grid Electric Distribution Service Territories'. This service provides geographic boundaries for National Grid's electric distribution service territories including tax districts, operating districts, and counties to support operational management and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7ef41a2232247fc87f07012c268fd70
- Service: https://services.arcgis.com/SakNiE5NudxjI5ba/arcgis/rest/services/Service_Territory_Reference_Various_Scales/FeatureServer
- Layer: `Tax_Districts` (`esriGeometryPolygon`)
- Owner: `IMAP_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
