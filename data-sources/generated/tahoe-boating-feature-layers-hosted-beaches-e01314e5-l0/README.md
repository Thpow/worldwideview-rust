# Tahoe Boating Feature Layers (Hosted) — Beaches

WorldWideView Rust data-source package for `arcgis.e01314e5c0eb.l0`.

ArcGIS FeatureServer layer 'Beaches' from 'Tahoe Boating Feature Layers (Hosted)'. Hosted feature layers that support the Tahoe Boating App, including marinas, no-wake zones, boat ramps, beaches, and other key on-water navigation and safety features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e01314e5c0eb49b2b32e678e2ee71cd1
- Service: https://services5.arcgis.com/fXXSUzHD5JjcOt1v/arcgis/rest/services/TahoeBoating/FeatureServer
- Layer: `Beaches` (`esriGeometryPoint`)
- Owner: `amydalayna`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
