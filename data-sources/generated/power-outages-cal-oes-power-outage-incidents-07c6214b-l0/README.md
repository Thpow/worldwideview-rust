# Power Outages (CAL OES) — Power Outage Incidents

WorldWideView Rust data-source package for `arcgis.07c6214b5d74.l0`.

ArcGIS FeatureServer layer 'Power Outage Incidents' from 'Power Outages (CAL OES)'. Identifies vulnerability zones, historical outage areas, and backup generator assets across the Carmel Area Wastewater District to support emergency operations and guarantee continuous sewer service during electrical grid failures.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07c6214b5d7441a3928b9eb0bbc43743
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Power_Outages_(View)/FeatureServer
- Layer: `Power Outage Incidents` (`esriGeometryPoint`)
- Owner: `CarmelWastewater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
