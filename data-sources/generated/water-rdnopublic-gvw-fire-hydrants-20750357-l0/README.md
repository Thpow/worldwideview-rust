# Water RDNOPublic — GVW Fire Hydrants

WorldWideView Rust data-source package for `arcgis.2075035799f3.l0`.

ArcGIS FeatureServer layer 'GVW Fire Hydrants' from 'Water_RDNOPublic'. Water Utility data for the water network. The features captured include pipes, valves, PRV's, Pumps and Reservoirs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2075035799f3460aa8811cdaec037685
- Service: https://services9.arcgis.com/04wUduAOPwyQh4Za/arcgis/rest/services/Water_RDNOPublic/FeatureServer
- Layer: `GVW Fire Hydrants` (`esriGeometryPoint`)
- Owner: `RDNO_AGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
