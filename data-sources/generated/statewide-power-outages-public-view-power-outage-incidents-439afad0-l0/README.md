# Statewide Power Outages (Public View) — Power Outage Incidents

WorldWideView Rust data-source package for `arcgis.439afad071eb.l0`.

ArcGIS FeatureServer layer 'Power Outage Incidents' from 'Statewide Power Outages (Public View)'. California Governor's Office of Emergency Services (Cal OES) Tracked Power Outage information for California. Updated every 15 Minutes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=439afad071eb4754903906aff1946719
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Power_Outages_(View)/FeatureServer
- Layer: `Power Outage Incidents` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
